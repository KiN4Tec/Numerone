use crate::{
	ast::{ASTNode, ASTNodeValue, Operator},
	errors::ParsingError,
	lexer::Lexer,
	token::{Token, TokenType},
};

pub struct Parser<'a> {
	input: std::iter::Peekable<Lexer<'a>>,
	last_token: Option<Token>,
}

//////////////////////////
////// Constructors //////
//////////////////////////

impl<'a> Parser<'a> {
	pub fn new(input: Lexer<'a>) -> Self {
		Self {
			input: input.peekable(),
			last_token: None,
		}
	}
}

/////////////////////
////// Parsing //////
/////////////////////

impl<'a> Parser<'a> {
	pub fn parse(&mut self) -> Result<ASTNode, ParsingError> {
		self.parse_stmt()
	}

	fn parse_stmt(&mut self) -> Result<ASTNode, ParsingError> {
		let mut res = self.parse_expr()?;

		let t = match self.next_token()? {
			Some(token) => token,
			None => {
				res.print_result = true;
				unreachable!("We've somehow passed the EOF token at the end of the tokens array");
			},
		};

		match t.value {
			TokenType::EndOfFile | TokenType::EndOfLine => {
				res.print_result = true;
			},

			TokenType::SemiColon => {
				res.print_result = false;
			},

			token => {
				return Err(ParsingError::UnexpectedToken {
					expected: Some(TokenType::EndOfFile.stringify()),
					found: Some(token.stringify()),
				});
			},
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
					found: Some(op.as_token().stringify()),
				});
			},
		};

		Ok(res)
	}

	fn parse_expr(&mut self) -> Result<ASTNode, ParsingError> {
		self.parse_arithmatic_expr(false)
	}

	fn parse_arithmatic_expr(&mut self, is_inside_matrix: bool) -> Result<ASTNode, ParsingError> {
		let mut temp: Vec<TokenType> = vec![];
		let mut res: Vec<ASTNodeValue> = vec![];
		let mut last_was_operand = false;

		while let Some(token) = self.next_token()? {
			if last_was_operand && token.is_considered_operand() {
				// e.g. 1 1
				if is_inside_matrix && !token.is_prefixed {
					self.push_back(token);
					break;
				} else {
					return Err(ParsingError::InvalidArithmaticExpression);
				}
			}

			if !last_was_operand && token.is_considered_operator() {
				if token.value == TokenType::Minus && token.is_postfixed {
					// e.g. 1 + -1 or 1 + ---1 (increment and decrement operators are not yet supported)
					res.push(ASTNodeValue::Number(-1.0));

					let mut asterisk = Token::from_type(TokenType::Asterisk);
					asterisk.is_postfixed = true;
					self.push_back(asterisk); // To go through the precedence check operation

					last_was_operand = true; // Because last was the -1 we just pushed into res, and the asterisk is the next token
					continue;
				} else {
					// e.g. 1 + * 1
					return Err(ParsingError::InvalidArithmaticExpression);
				}
			}

			match token.value {
				TokenType::NumericLiteral(n) => {
					res.push(ASTNodeValue::Number(n));
					last_was_operand = true;
				},

				TokenType::Identifier(var_name) => {
					res.push(ASTNodeValue::Variable(var_name));
					last_was_operand = true;
				},

				TokenType::OpenBracket => {
					self.push_back(token.clone());
					res.push(self.parse_matrix()?);
					last_was_operand = true;
				},

				TokenType::Plus
				| TokenType::Minus
				| TokenType::Asterisk
				| TokenType::Slash
				| TokenType::Equal => {
					let precedence = Operator::try_from(&token.value).unwrap().precedence();

					while let Some(last) = temp.pop_if(|last| {
						*last != TokenType::OpenParen
							&& precedence >= Operator::try_from(last).unwrap().precedence()
					}) {
						res.push(ASTNodeValue::Operator(last.try_into().unwrap()));
					}

					temp.push(token.value);
					last_was_operand = false;
				},

				TokenType::OpenParen => {
					temp.push(token.value);
					last_was_operand = false;
				},

				TokenType::CloseParen => {
					loop {
						match temp.pop() {
							Some(TokenType::OpenParen) => break,
							Some(o) => {
								res.push(ASTNodeValue::Operator(Operator::try_from(o).unwrap()))
							},
							None => return Err(ParsingError::UnmatchedCloseParen),
						}
					}
					last_was_operand = true;
				},

				TokenType::Comma
				| TokenType::SemiColon
				| TokenType::CloseBracket
				| TokenType::EndOfLine
				| TokenType::EndOfFile => {
					if !last_was_operand && !is_inside_matrix {
						return Err(ParsingError::InvalidArithmaticExpression);
					}

					self.push_back(token);
					break;
				},
			}

			// End of cell detection with no comma
			// 1 -1 vs 1 - 1
			#[allow(clippy::collapsible_if, reason = "readability")]
			if is_inside_matrix && !token.is_postfixed {
				if let Some(Ok(next)) = self.input.peek()
					&& next.value == TokenType::Minus
					&& next.is_postfixed
				{
					break;
				}
			}
		}

		while let Some(operator) = temp.pop() {
			if operator == TokenType::OpenParen {
				return Err(ParsingError::UnmatchedOpenParen);
			} else {
				res.push(ASTNodeValue::Operator(
					Operator::try_from(operator).unwrap(),
				));
			}
		}

		if res.is_empty() {
			return Err(ParsingError::UnexpectedEmptyExpr);
		}

		res.reverse();

		if res.len() == 1 {
			Ok(ASTNode::from(res.pop().unwrap()))
		} else {
			Ok(ASTNode::from(ASTNodeValue::ArithmaticExpr(res)))
		}
	}

	fn parse_matrix(&mut self) -> Result<ASTNodeValue, ParsingError> {
		assert_eq!(
			self.next_token().unwrap().unwrap().value,
			TokenType::OpenBracket
		);

		let mut mat = Vec::new();

		// Empty Matrix Detection
		let first_token = self.input.next().unwrap()?;
		match first_token.value {
			TokenType::EndOfFile => return Err(ParsingError::IncompleteStatement),

			// Empty Matrix
			TokenType::CloseBracket => return Ok(ASTNodeValue::Matrix(mat)),

			// Empty Row or Empty Column -> Empty Matrix
			TokenType::SemiColon | TokenType::Comma | TokenType::EndOfLine => {
				while let Some(Ok(t)) = self.input.peek()
					&& matches!(
						t.value,
						TokenType::SemiColon | TokenType::Comma | TokenType::EndOfLine
					) {
					self.input.next();
				}

				return if let Some(t) = self.input.next()
					&& t?.value == TokenType::CloseBracket
				{
					Ok(ASTNodeValue::Matrix(mat))
				} else {
					Err(ParsingError::IncompleteStatement)
				};
			},

			_ => self.push_back(first_token),
		}

		// Actual Matrix Parsing
		let mut matrix_row_len = 0;
		while let Some(token) = self.next_token()? {
			match token.value {
				TokenType::SemiColon | TokenType::EndOfLine => continue,
				TokenType::CloseBracket => break,
				TokenType::EndOfFile => return Err(ParsingError::IncompleteStatement),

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

		while let Some(token) = self.next_token()? {
			match token.value {
				TokenType::Comma => continue,

				TokenType::SemiColon | TokenType::CloseBracket => {
					self.push_back(token);
					break;
				},

				TokenType::EndOfFile => return Err(ParsingError::IncompleteStatement),

				_ => {
					self.push_back(token);
					let cell = self.parse_matrix_cell()?;
					row.push(cell);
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

/////////////////////
////// Utility //////
/////////////////////

impl<'a> Parser<'a> {
	fn next_token(&mut self) -> Result<Option<Token>, ParsingError> {
		if self.last_token.is_some() {
			return Ok(std::mem::take(&mut self.last_token));
		}

		// The ? operator here is turning the `TokenizationError` into `ParsingError::TokenizationError`
		Ok(self.input.next().transpose()?)
	}

	fn push_back(&mut self, token: Token) {
		if let Some(token) = &self.last_token {
			panic!("We tried to push back a token while `last_token` wasn't empty ({token:?})");
		}
		self.last_token = Some(token);
	}
}
