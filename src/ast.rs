use crate::{
	errors::ParsingError,
	token::{Token, TokenType},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ASTNode {
	pub value: ASTNodeValue,
	pub store_in_ans: bool,
	pub print_result: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ASTNodeValue {
	Program(Vec<ASTNode>),
	Block(Vec<ASTNode>),
	IfStmt {
		condition: Box<ASTNode>,
		true_branch: Box<ASTNode>,
		false_branch: Option<Box<ASTNode>>,
	},
	Variable(String),
	Number(f64),
	Matrix(Vec<Vec<ASTNode>>),
	Operator(Operator),
	ArithmaticExpr(Vec<ASTNodeValue>),
}

impl From<ASTNodeValue> for ASTNode {
	fn from(value: ASTNodeValue) -> Self {
		Self {
			value,
			store_in_ans: false,
			print_result: false,
		}
	}
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operator {
	Add,
	Subtract,
	Multiply,
	Divide,
	Assign,
}

impl Operator {
	pub fn precedence(&self) -> u8 {
		match self {
			Operator::Multiply | Operator::Divide => 3,
			Operator::Add | Operator::Subtract => 2,
			Operator::Assign => 1,
			// Token::OpenParen | None => 0
		}
	}

	pub fn into_token(self) -> Token {
		self.into()
	}
}

impl TryFrom<TokenType> for Operator {
	type Error = ParsingError;

	fn try_from(input: TokenType) -> Result<Self, Self::Error> {
		Self::try_from(&input)
	}
}

impl TryFrom<Token> for Operator {
	type Error = ParsingError;

	fn try_from(input: Token) -> Result<Self, Self::Error> {
		Self::try_from(&input.value)
	}
}

impl TryFrom<&TokenType> for Operator {
	type Error = ParsingError;

	fn try_from(input: &TokenType) -> Result<Self, Self::Error> {
		match input {
			TokenType::Plus => Ok(Self::Add),
			TokenType::Minus => Ok(Self::Subtract),
			TokenType::Asterisk => Ok(Self::Multiply),
			TokenType::Slash => Ok(Self::Divide),
			TokenType::Equal => Ok(Self::Assign),
			t => Err(ParsingError::UnexpectedToken {
				expected: Some(String::from("Binary Operator")),
				found: Some(t.stringify()),
			}),
		}
	}
}

impl TryFrom<&Token> for Operator {
	type Error = ParsingError;

	fn try_from(input: &Token) -> Result<Self, Self::Error> {
		Self::try_from(&input.value)
	}
}

impl TryFrom<&mut TokenType> for Operator {
	type Error = ParsingError;

	fn try_from(input: &mut TokenType) -> Result<Self, Self::Error> {
		Self::try_from(&*input) // Somehow this works ?!
	}
}

impl TryFrom<&mut Token> for Operator {
	type Error = ParsingError;

	fn try_from(input: &mut Token) -> Result<Self, Self::Error> {
		Self::try_from(&input.value)
	}
}
