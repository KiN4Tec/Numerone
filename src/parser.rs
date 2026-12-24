use crate::{
	ast::{ASTNode, ASTNodeValue, Operator},
	errors::ParsingError,
	lexer::Lexer,
	token::{Token, TokenType},
};

pub struct Parser<'a> {
	input: Lexer<'a>,
	last_token: Option<Token>,
}

//////////////////////////
////// Constructors //////
//////////////////////////

impl<'a> Parser<'a> {
	pub fn new(input: Lexer<'a>) -> Self {
		Self {
			input,
			last_token: None,
		}
	}
}

/////////////////////
////// Parsing //////
/////////////////////

impl<'a> Parser<'a> {
	pub fn parse(&mut self) -> Result<ASTNode, ParsingError> {
		let mut res = vec![];

		while !self.is_next_eq(TokenType::EndOfFile) {
			res.push(self.parse_stmt()?);
			self.skip_eols();
		}

		Ok(ASTNode::from(ASTNodeValue::Program(res)))
	}

	fn parse_stmt(&mut self) -> Result<ASTNode, ParsingError> {
		let mut res = match self.peek_expect()?.value {
			TokenType::If => return self.parse_if_stmt(),

			_ => self.parse_expr()?,
		};

		let end_of_stmt =
			self.next_expect_if(Token::is_stmt_ending, Some("Newline or SemiColon"))?;
		if end_of_stmt.value != TokenType::SemiColon {
			res.print_result = true;
		}

		res.store_in_ans = match res.value {
			ASTNodeValue::Number(_) => true,
			ASTNodeValue::Matrix(_) => true,

			ASTNodeValue::ArithmaticExpr(ref expr) => {
				!expr.contains(&ASTNodeValue::Operator(Operator::Assign))
			},

			ASTNodeValue::Variable(_) => false,

			ASTNodeValue::Operator(op) => {
				return Err(ParsingError::UnexpectedToken {
					expected: None,
					found: Some(op.into_token().stringify()),
				});
			},

			_ => false, // Blocks and Programs
		};

		Ok(res)
	}

	fn parse_if_stmt(&mut self) -> Result<ASTNode, ParsingError> {
		self.next_expect_eq(TokenType::If)?;

		self.peek_expect_eq(TokenType::OpenParen)?;
		let condition = self.parse_expr()?;
		// The expression will consume `CloseParen`
		self.next_expect_eq(TokenType::EndOfLine)?;

		let body = self.parse_block()?;

		self.next_expect_eq(TokenType::EndIf)?;

		Ok(ASTNode::from(ASTNodeValue::IfStmt {
			condition: Box::new(condition),
			true_branch: Box::new(body),
			false_branch: None, // TODO: Implement `else` statement
		}))
	}

	fn parse_block(&mut self) -> Result<ASTNode, ParsingError> {
		let mut res = Vec::new();

		while !self.is_peek_if(Token::is_block_ending) {
			res.push(self.parse_stmt()?);
		}

		if self.is_peek_eq(TokenType::EndOfFile) {
			return Err(ParsingError::UnfinishedBlock);
		}

		Ok(ASTNode::from(ASTNodeValue::Block(res)))
	}

	fn parse_expr(&mut self) -> Result<ASTNode, ParsingError> {
		self.parse_arithmatic_expr(false)
	}

	// Parses an arithmetic expression using the Shunting Yard algorithm into a Reverse Polish Notation (RPN) stack.
	fn parse_arithmatic_expr(&mut self, is_inside_matrix: bool) -> Result<ASTNode, ParsingError> {
		let mut operators: Vec<TokenType> = vec![];
		let mut res: Vec<ASTNodeValue> = vec![];
		let mut last_was_operand = false;

		while let Some(token) = self.next()? {
			// Consecutive Operand Detection
			if last_was_operand && token.is_righthand_operand() {
				// e.g. 1 1
				if is_inside_matrix && !token.is_prefixed {
					// e.g. [1 1]
					self.push_back(token);
					break;
				} else {
					// e.g. [(1)1] or 1(1)
					return Err(ParsingError::InvalidArithmaticExpression);
				}
			}

			// Consecutive Operator Detection
			if !last_was_operand && token.is_righthand_operator() {
				// Negation
				if token.value == TokenType::Minus && token.is_postfixed {
					// e.g. 1 + -1 or 1 + ---1 (increment and decrement operators are not yet supported)
					res.push(ASTNodeValue::Number(-1.0));

					let mut asterisk = token; // To retain the `Minus` token properties (e.g. is_postfixed)
					asterisk.value = TokenType::Asterisk;
					self.push_back(asterisk); // To go through the precedence check operation

					last_was_operand = true; // Because last is now the -1 we just pushed into `res`, and the asterisk is the next token
					continue;
				} else {
					// e.g. 1 + * 1
					return Err(ParsingError::InvalidArithmaticExpression);
				}
			}

			match token.value {
				TokenType::NumericLiteral(n) => {
					res.push(ASTNodeValue::Number(n));
				},

				TokenType::Identifier(ref var_name) => {
					res.push(ASTNodeValue::Variable(var_name.clone()));
				},

				TokenType::OpenBracket => {
					self.push_back(token.clone());
					res.push(self.parse_matrix()?);
				},

				TokenType::Plus
				| TokenType::Minus
				| TokenType::Asterisk
				| TokenType::Slash
				| TokenType::Equal => {
					let precedence = Operator::try_from(&token.value).unwrap().precedence();

					while let Some(last) = operators.pop_if(|last| {
						*last != TokenType::OpenParen
							&& precedence >= Operator::try_from(last).unwrap().precedence()
					}) {
						res.push(ASTNodeValue::Operator(last.try_into().unwrap()));
					}

					operators.push(token.clone().value);
				},

				TokenType::OpenParen => {
					operators.push(token.clone().value);
				},

				TokenType::CloseParen => loop {
					match operators.pop() {
						Some(TokenType::OpenParen) => break,
						Some(o) => res.push(ASTNodeValue::Operator(Operator::try_from(o).unwrap())),
						None => return Err(ParsingError::UnmatchedCloseParen),
					}
				},

				TokenType::Comma
				| TokenType::SemiColon
				| TokenType::EndOfLine
				| TokenType::EndOfFile => {
					self.push_back(token);
					break;
				},

				TokenType::CloseBracket => {
					if is_inside_matrix {
						self.push_back(token);
						break;
					} else {
						return Err(ParsingError::UnmatchedCloseBracket);
					}
				},

				TokenType::If | TokenType::EndIf => unreachable!(),
			}

			//? HACK: Decide later if we change the architecture if we want to add the START of a matrix
			//? `TokenType::OpenBracket` to `TokenType::is_lefthand_operand()` to detect a matrix on the left.
			//? Because inside of a matrix it makes sense to consider `TokenType::OpenBracket` as a lefthand operator
			//? just like `TokenType::OpenParen`. Maybe a lefthand operator AND operand at the same time?
			last_was_operand = token.is_lefthand_operand() || token == TokenType::OpenBracket;

			// End-of-cell detection with no comma
			// 1 -1 vs 1 - 1
			if is_inside_matrix
				&& let Some(next) = self.peek_eq(TokenType::Minus)
				&& !next.is_prefixed
				&& next.is_postfixed
			{
				break;
			}
		}

		// Result

		if res.is_empty() {
			return Err(ParsingError::UnexpectedEmptyExpr);
		}

		if !last_was_operand {
			return Err(ParsingError::InvalidArithmaticExpression);
		}

		// Operators Array Flushing
		while let Some(operator) = operators.pop() {
			if operator == TokenType::OpenParen {
				return Err(ParsingError::UnmatchedOpenParen);
			} else {
				res.push(ASTNodeValue::Operator(
					Operator::try_from(operator).unwrap(),
				));
			}
		}

		res.reverse();

		if res.len() == 1 {
			Ok(ASTNode::from(res.pop().unwrap()))
		} else {
			Ok(ASTNode::from(ASTNodeValue::ArithmaticExpr(res)))
		}
	}

	fn parse_matrix(&mut self) -> Result<ASTNodeValue, ParsingError> {
		self.next_expect_eq(TokenType::OpenBracket)?;

		let mut mat = Vec::new();

		// Empty Matrix Detection
		let first_token = self.next_expect()?;
		match first_token.value {
			TokenType::EndOfFile => return Err(ParsingError::UnexpectedEOF),

			// Empty Matrix
			TokenType::CloseBracket => return Ok(ASTNodeValue::Matrix(mat)),

			// Empty Row or Empty Column -> Empty Matrix
			TokenType::Comma | TokenType::SemiColon | TokenType::EndOfLine => {
				while self.is_next_if(|t| {
					matches!(
						t.value,
						TokenType::Comma | TokenType::SemiColon | TokenType::EndOfLine
					)
				}) {}

				return if self.is_next_eq(TokenType::CloseBracket) {
					Ok(ASTNodeValue::Matrix(mat))
				} else {
					Err(ParsingError::IncompleteMatrix)
				};
			},

			_ => self.push_back(first_token),
		}

		// Actual Matrix Parsing
		let mut matrix_row_len = 0;
		while let Some(token) = self.next()? {
			match token.value {
				TokenType::SemiColon | TokenType::EndOfLine => continue,
				TokenType::CloseBracket => break,
				TokenType::EndOfFile => return Err(ParsingError::IncompleteMatrix),

				_ => {
					self.push_back(token);
					let row = self.parse_matrix_row()?;

					if matrix_row_len == 0 {
						matrix_row_len = row.len();
					} else if row.len() != matrix_row_len {
						return Err(ParsingError::InconsistantMatrixWidth(
							matrix_row_len,
							row.len(),
						));
					}

					mat.push(row);
				},
			}
		}

		Ok(ASTNodeValue::Matrix(mat))
	}

	fn parse_matrix_row(&mut self) -> Result<Vec<ASTNode>, ParsingError> {
		let mut row = vec![];

		while let Some(token) = self.next()? {
			match token.value {
				TokenType::Comma => continue,

				TokenType::SemiColon | TokenType::EndOfLine | TokenType::CloseBracket => {
					self.push_back(token);
					break;
				},

				TokenType::EndOfFile => return Err(ParsingError::IncompleteMatrix),

				_ => {
					self.push_back(token);
					row.push(self.parse_matrix_cell()?);
				},
			}
		}

		Ok(row)
	}

	#[inline]
	fn parse_matrix_cell(&mut self) -> Result<ASTNode, ParsingError> {
		self.parse_arithmatic_expr(true)
	}
}

//////////////////////////////
////// Token Operations //////
//////////////////////////////

/*
 *	Naming Convention:
 *
 * 	Prefixes:
 * 		- is: Indecates that the function returns `true` if the output `is_some`, and `false` otherwise
 *
 *	Suffixes:
 *		- if: Indecates that the function takes a closure and checkes it against the next token.
 *		Consuming and returning the next token if they match, or pushes it back, and returning `None` otherwise.
 * 		- eq: Like `_if` but takes a `TokenType` instead and compares it with the next token.
 *
 *	Actions:
 *		- peek: Checks the next token without consuming it, returning a reference to it if it exists.
 *		Or a `ParsingError` if the next token is an error, and `None` otherwise.
 *		- next: Like `peek`, but consumes and returns the next token if it exists.
 *		- expect: Like `next`, but returns a `ParsingError::UnexpectedToken` if the next token is `None` or doesn't match the expected token.
 *
 *	Why this convention?
 *	Naming things is hard, ok?
 */

////////// Misc

#[allow(unused)]
impl<'a> Parser<'a> {
	#[inline]
	fn skip_eols(&mut self) {
		while self.is_next_eq(TokenType::EndOfLine) {}
	}

	#[inline]
	fn advance(&mut self) -> Result<(), ParsingError> {
		self.next()?;
		Ok(())
	}

	#[inline]
	fn push_back(&mut self, token: Token) {
		if let Some(ref token) = self.last_token {
			panic!("We tried to push back a token while `last_token` wasn't empty ({token:?})");
		}
		self.last_token = Some(token);
	}
}

////////// Peek

#[allow(unused)]
impl<'a> Parser<'a> {
	fn peek(&mut self) -> Result<Option<&Token>, ParsingError> {
		if self.last_token.is_none() {
			match self.next()? {
				Some(token) => self.push_back(token),
				None => return Ok(None),
			}
		}

		Ok(self.last_token.as_ref())
	}

	#[inline]
	fn peek_if(&mut self, condition: impl FnOnce(&Token) -> bool) -> Option<&Token> {
		match self.peek() {
			Ok(Some(token)) if condition(token) => Some(token),
			_ => None,
		}
	}

	#[inline]
	fn peek_eq(&mut self, token_type: TokenType) -> Option<&Token> {
		self.peek_if(|token| token.value == token_type)
	}

	#[inline]
	fn is_peek_if(&mut self, condition: impl FnOnce(&Token) -> bool) -> bool {
		self.peek_if(condition).is_some()
	}

	#[inline]
	fn is_peek_eq(&mut self, token_type: TokenType) -> bool {
		self.peek_eq(token_type).is_some()
	}
}

////////// Next

#[allow(unused)]
impl<'a> Parser<'a> {
	fn next(&mut self) -> Result<Option<Token>, ParsingError> {
		if self.last_token.is_none() {
			return self
				.input
				.next()
				.transpose()
				.map_err(ParsingError::TokenizationError);
		}

		Ok(std::mem::take(&mut self.last_token))
	}

	#[inline]
	fn next_if(&mut self, condition: impl FnOnce(&Token) -> bool) -> Option<Token> {
		match self.peek() {
			Ok(Some(token)) if condition(token) => self.next().unwrap(),
			_ => None,
		}
	}

	#[inline]
	fn next_eq(&mut self, token_type: TokenType) -> Option<Token> {
		self.next_if(|token| token.value == token_type)
	}

	#[inline]
	fn is_next_if(&mut self, condition: impl FnOnce(&Token) -> bool) -> bool {
		self.next_if(condition).is_some()
	}

	#[inline]
	fn is_next_eq(&mut self, token_type: TokenType) -> bool {
		self.next_eq(token_type).is_some()
	}
}

////////// Expect

#[allow(unused)]
impl<'a> Parser<'a> {
	#[inline]
	fn next_expect(&mut self) -> Result<Token, ParsingError> {
		match self.next()? {
			Some(token) => Ok(token),
			None => Err(ParsingError::UnexpectedEOF),
		}
	}

	#[inline]
	fn next_expect_if(
		&mut self,
		condition: impl FnOnce(&Token) -> bool,
		error_string: Option<&str>,
	) -> Result<Token, ParsingError> {
		match self.next()? {
			Some(token) if condition(&token) => Ok(token),
			token => Err(ParsingError::UnexpectedToken {
				expected: error_string.map(|s| s.to_string()),
				found: token.map(|t| t.value.stringify()),
			}),
		}
	}

	#[inline]
	fn next_expect_eq(&mut self, expected: TokenType) -> Result<Token, ParsingError> {
		self.next_expect_if(|t| t.value == expected, Some(expected.stringify().as_str()))
	}

	#[inline]
	fn peek_expect(&mut self) -> Result<&Token, ParsingError> {
		match self.peek()? {
			Some(token) => Ok(token),
			None => Err(ParsingError::UnexpectedEOF),
		}
	}

	#[inline]
	fn peek_expect_eq(&mut self, expected: TokenType) -> Result<&Token, ParsingError> {
		match self.peek()? {
			Some(token) if *token == expected => Ok(token),
			token => Err(ParsingError::UnexpectedToken {
				expected: Some(expected.stringify()),
				found: token.map(|t| t.value.stringify()),
			}),
		}
	}
}
