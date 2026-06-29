use crate::{
	ast::Operator,
	errors::{TokenizationError, TokenizationErrorKind},
};

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
	pub value: TokenType,
	pub is_prefixed: bool,
	pub is_postfixed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
	Plus,     // +
	Minus,    // -
	Asterisk, // *
	Slash,    // /
	Equal,    // =

	OpenParen,    // )
	CloseParen,   // (
	OpenBracket,  // [
	CloseBracket, // ]
	// OpenCurly,    // {
	// CloseCurly,   // }
	NumericLiteral(f64),
	Identifier(String),

	Comma,     // ,
	SemiColon, // ;
	EndOfLine,
	EndOfFile,
}

#[macro_export]
macro_rules! tok {
	($t: ident) => {
		Token::from_type(TokenType::$t)
	};
	($t:ident($v:expr)) => {
		Token::from_type(TokenType::$t($v))
	};
}

impl Token {
	pub fn from_type(input: TokenType) -> Self {
		Self {
			value: input,
			is_prefixed: false,
			is_postfixed: false,
		}
	}
}

impl Token {
	pub fn is_considered_operator(&self) -> bool {
		self.value.is_considered_operator()
	}
	pub fn is_considered_operand(&self) -> bool {
		self.value.is_considered_operand()
	}
}

impl Token {
	pub fn stringify(&self) -> String {
		self.value.stringify()
	}
}

impl std::cmp::PartialEq<TokenType> for Token {
	fn eq(&self, other: &TokenType) -> bool {
		self.value == *other
	}
}

impl std::fmt::Display for Token {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.value.stringify())
	}
}

impl From<TokenType> for Token {
	fn from(input: TokenType) -> Self {
		Self::from_type(input)
	}
}

impl TokenType {
	pub fn is_considered_operator(&self) -> bool {
		self.is_operator() || self == &TokenType::CloseParen
	}
	pub fn is_considered_operand(&self) -> bool {
		self.is_operand() || matches!(self, Self::OpenParen | Self::OpenBracket)
	}

	pub fn is_operator(&self) -> bool {
		matches!(
			self,
			Self::Equal | Self::Plus | Self::Minus | Self::Asterisk | Self::Slash
		)
	}
	pub fn is_operand(&self) -> bool {
		matches!(self, Self::Identifier(_) | Self::NumericLiteral(_))
	}
}

impl TokenType {
	pub fn stringify(&self) -> String {
		let res = match self {
			Self::Plus => "Add",
			Self::Minus => "Minus",
			Self::Asterisk => "Asterisk",
			Self::Slash => "Slash",
			Self::Equal => "Equal",

			Self::OpenParen => "OpenParen",
			Self::CloseParen => "CloseParen",
			Self::OpenBracket => "OpenBracket",
			Self::CloseBracket => "CloseBracket",
			// Self::OpenCurly => "OpenCurly",
			// Self::CloseCurly => "CloseCurly",
			Self::NumericLiteral(number) => {
				if number.is_nan() {
					"NumericLiteral"
				} else {
					return format!("NumericLiteral: {number}");
				}
			},

			Self::Identifier(name) => {
				if name.is_empty() {
					"Identifier"
				} else {
					return format!("Identifier: {name}");
				}
			},

			Self::Comma => "Comma",
			Self::SemiColon => "SemiColon",
			Self::EndOfLine => "EndOfLine",
			Self::EndOfFile => "EndOfFile",
		};

		res.to_string()
	}
}

impl std::fmt::Display for TokenType {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.stringify())
	}
}

impl From<Operator> for Token {
	fn from(input: Operator) -> Self {
		Self {
			value: input.into(),
			is_prefixed: false,
			is_postfixed: false,
		}
	}
}

impl From<Operator> for TokenType {
	fn from(input: Operator) -> Self {
		match input {
			Operator::Add => Self::Plus,
			Operator::Subtract => Self::Minus,
			Operator::Multiply => Self::Asterisk,
			Operator::Divide => Self::Slash,
			Operator::Assign => Self::Equal,
		}
	}
}

impl std::str::FromStr for Token {
	type Err = TokenizationError;

	fn from_str(input: &str) -> Result<Self, Self::Err> {
		Ok(Self::from_type(TokenType::from_str(input)?))
	}
}

impl std::str::FromStr for TokenType {
	type Err = TokenizationError;

	fn from_str(input: &str) -> Result<Self, Self::Err> {
		match input {
			"+" => return Ok(Self::Plus),
			"-" => return Ok(Self::Minus),
			"*" => return Ok(Self::Asterisk),
			"/" => return Ok(Self::Slash),
			"=" => return Ok(Self::Equal),

			"(" => return Ok(Self::OpenParen),
			")" => return Ok(Self::CloseParen),
			"[" => return Ok(Self::OpenBracket),
			"]" => return Ok(Self::CloseBracket),

			// "{" => return Ok(Self::OpenCurly),
			// "}" => return Ok(Self::CloseCurly),
			"," => return Ok(Self::Comma),
			";" => return Ok(Self::SemiColon),

			_ => {},
		};

		let input = input.to_string();

		let first = match input.chars().next() {
			Some(c) => c,
			None => {
				return Err(TokenizationError::new(
					TokenizationErrorKind::EmptyString,
					Some(input),
					None,
				));
			},
		};

		match first {
			'0'..='9' => match input.parse() {
				Ok(n) => Ok(Self::NumericLiteral(n)),
				Err(e) => Err(TokenizationError::new(
					TokenizationErrorKind::NotANumber,
					Some(input),
					Some(e.to_string()),
				)),
			},

			'A'..='Z' | 'a'..='z' | '_' => {
				for c in input.chars() {
					if !c.is_ascii_alphanumeric() && c != '_' {
						return Err(TokenizationError::new(
							TokenizationErrorKind::UnexpectedChar(c),
							Some(input),
							None,
						));
					}
				}
				Ok(Self::Identifier(input))
			},

			first => Err(TokenizationError::new(
				TokenizationErrorKind::UnexpectedChar(first),
				Some(input),
				None,
			)),
		}
	}
}
