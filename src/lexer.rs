use crate::{
	errors::{TokenizationError, TokenizationErrorKind},
	tok,
	token::{Token, TokenType},
};
use std::str::Chars;

pub struct Lexer<'l> {
	input: std::iter::Peekable<Chars<'l>>,
	last_was_postfixed: bool,
	is_last_eol_returned: bool,
	is_eof_retruned: bool,
}

//////////////////////////
////// Constructors //////
//////////////////////////

impl<'l> Lexer<'l> {
	pub fn new(input: Chars<'l>) -> Self {
		Self {
			input: input.peekable(),
			last_was_postfixed: false,
			is_last_eol_returned: false,
			is_eof_retruned: false,
		}
	}
}

//////////////////////////
////// Tokenization //////
//////////////////////////

impl<'l> Iterator for Lexer<'l> {
	type Item = Result<Token, TokenizationError>;

	fn next(&mut self) -> Option<Self::Item> {
		if self.input.peek().is_none() {
			if self.is_eof_retruned {
				return None;
			}

			if !self.is_last_eol_returned {
				self.is_last_eol_returned = true;
				return Some(Ok(tok!(EndOfLine)));
			}

			self.is_eof_retruned = true;
			return Some(Ok(tok!(EndOfFile)));
		}

		let value: Result<TokenType, TokenizationError> = match self.input.peek().unwrap() {
			'+' | '-' | '*' | '/' | '(' | ')' | '[' | ']' | '{' | '}' | '=' | ',' | ';' => {
				self.input.next().unwrap().to_string().parse()
			},

			'0'..='9' => self.tokenize_number(),
			'A'..='Z' | 'a'..='z' | '_' => self.tokenize_identifier(),

			c if c.is_ascii_whitespace() => return self.tokenize_or_skip_whitespace(),

			&c => Err(TokenizationError::new(
				TokenizationErrorKind::UnexpectedChar(c),
				None,
				None,
			)),
		};

		let is_prefixed = self.last_was_postfixed;
		let is_postfixed = self.input.peek().is_some_and(|c| !c.is_ascii_whitespace());

		self.last_was_postfixed = is_postfixed;
		Some(value.map(|value| Token {
			value,
			is_prefixed,
			is_postfixed,
		}))
	}
}

impl<'l> Lexer<'l> {
	fn tokenize_or_skip_whitespace(&mut self) -> Option<Result<Token, TokenizationError>> {
		assert!(self.input.peek().unwrap().is_ascii_whitespace());

		let mut next_is_eol = false;
		while let Some(c) = self.input.next_if(char::is_ascii_whitespace) {
			if matches!(c, '\n' | '\r') {
				next_is_eol = true;
			}
		}

		if next_is_eol {
			if self.input.peek().is_none() {
				// EOF Detection
				self.is_last_eol_returned = true;
			}
			Some(Ok(tok!(EndOfLine)))
		} else {
			self.next()
		}
	}

	fn tokenize_identifier(&mut self) -> Result<TokenType, TokenizationError> {
		let mut res = self.input.next().unwrap().to_string();

		while let Some(c) = self
			.input
			.next_if(|c| c.is_ascii_alphanumeric() || c == &'_')
		{
			res.push(c);
		}

		res.parse()
	}

	fn tokenize_number(&mut self) -> Result<TokenType, TokenizationError> {
		assert!(self.input.peek().unwrap().is_ascii_digit());

		let mut res = String::new();
		let mut is_frac = false;
		let mut is_expo = false;

		while let Some(next) = self.input.peek() {
			match next {
				'0'..='9' => {
					res.push(self.input.next().unwrap());
				},

				'.' => {
					res.push(self.input.next().unwrap());

					if is_expo {
						return Err(TokenizationError::new(
							TokenizationErrorKind::UnexpectedChar('.'),
							Some(res),
							Some(String::from(
								"Could not parse a numeric literal with a floating point number after the 'e' in a scientific notation.",
							)),
						));
					}

					if is_frac {
						return Err(TokenizationError::new(
							TokenizationErrorKind::UnexpectedChar('.'),
							Some(res),
							Some(String::from(
								"Could not parse a numeric literal with more than one dot.",
							)),
						));
					}

					is_frac = true;
				},

				'e' | 'E' => {
					res.push(self.input.next().unwrap());

					if is_expo {
						return Err(TokenizationError::new(
							TokenizationErrorKind::UnexpectedChar('e'),
							Some(res),
							Some(String::from(
								"Could not parse a numeric literal with more than one 'e' suffix,\n(Invalid scientific notation :)",
							)),
						));
					}

					is_expo = true;
					is_frac = true;

					while self.input.next_if_eq(&'_').is_some() {}

					match self.input.next() {
						Some('+') => res.push('+'),
						Some('-') => res.push('-'),
						Some(c) if c.is_ascii_digit() => res.push(c),
						None | Some(_) => {
							return Err(TokenizationError::new(
								TokenizationErrorKind::UnexpectedChar('e'),
								Some(res),
								Some(String::from("A scientific notated number is not complete.")),
							));
						},
					}
				},

				'A'..='Z' | 'a'..='z' => {
					let next = self.input.next().unwrap();
					res.push(next);
					return Err(TokenizationError::new(
						TokenizationErrorKind::UnspportedSyntax(next.to_string()),
						Some(res),
						Some(String::from("Suffixes other than 'e' are not supported.")),
					));
				},

				'_' => {},

				_ => break,
			}
		}

		match res.parse() {
			Ok(n) => Ok(TokenType::NumericLiteral(n)),
			Err(e) => Err(TokenizationError::new(
				TokenizationErrorKind::NotANumber,
				Some(res),
				Some(e.to_string()),
			)),
		}
	}
}
