#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizationError {
	kind: TokenizationErrorKind,
	token_str: Option<String>,
	message: Option<String>,
}

impl TokenizationError {
	pub fn new(
		kind: TokenizationErrorKind,
		token_str: Option<String>,
		message: Option<String>,
	) -> TokenizationError {
		TokenizationError {
			kind,
			token_str,
			message,
		}
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenizationErrorKind {
	EmptyString,
	NotANumber,
	UnexpectedChar(char),
	UnspportedSyntax(String),
}

impl std::error::Error for TokenizationError {}
impl std::fmt::Display for TokenizationError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		use TokenizationErrorKind::*;

		let mut err_message = match &self.kind {
			EmptyString => String::from("Unexpected empty string"),
			NotANumber => String::from("Could not parse as number"),
			UnexpectedChar(c) => format!("Unexpected character '{}'", c.escape_default()),
			UnspportedSyntax(s) => format!("Unsupported syntax '{}'", s.escape_default()),
		};

		if let Some(token) = &self.token_str {
			err_message = format!(
				"{err_message}\nError found in string '{}'",
				token.escape_default()
			);
		}

		if let Some(message) = &self.message {
			err_message = format!("{err_message}\n{message}");
		}

		write!(f, "{err_message}")
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsingError {
	UnmatchedOpenParen,
	UnmatchedCloseParen,
	UnmatchedCloseBracket,
	UnexpectedEmptyExpr,

	IncompleteMatrix,
	InvalidArithmaticExpression,
	InconsistantMatrixWidth(usize, usize),

	UnfinishedBlock,
	UnexpectedEOF,
	UnexpectedToken {
		expected: Option<String>,
		found: Option<String>,
	},

	TokenizationError(TokenizationError),
}

impl std::error::Error for ParsingError {}
impl std::fmt::Display for ParsingError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::UnmatchedOpenParen => write!(f, "Unmatched opening parenthesis"),
			Self::UnmatchedCloseParen => write!(f, "Unmatched closing parenthesis"),
			Self::UnmatchedCloseBracket => write!(f, "Unmatched closing bracket"),
			Self::UnexpectedEmptyExpr => write!(f, "Unexpected empty expression"),

			Self::IncompleteMatrix => write!(f, "Incomplete Matrix"),
			Self::InvalidArithmaticExpression => write!(f, "Invalid Arithmatic Expression"),
			Self::InconsistantMatrixWidth(i, j) => {
				write!(f, "Inconsistant Matrix Width ({i} vs {j})")
			},

			Self::UnfinishedBlock => write!(f, "Unfinished block"),
			Self::UnexpectedEOF => write!(
				f,
				"We've somehow passed the EOF token at the end of the tokens array"
			),
			Self::UnexpectedToken { expected, found } => {
				let mut res = String::from("Unexpected token");
				if let Some(expected) = expected {
					res = format!("{res}, expected '{expected}'");
				}
				if let Some(found) = found {
					res = format!("{res}, found '{found}'");
				}
				write!(f, "{res}")
			},

			Self::TokenizationError(e) => write!(f, "{e}"),
		}
	}
}

impl From<TokenizationError> for ParsingError {
	fn from(err: TokenizationError) -> Self {
		Self::TokenizationError(err)
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvaluationError {
	NonexistantVar(String),
	NestedMatrices,
	DimensionsMismatch((usize, usize), (usize, usize)),
	NoninvertibleDivisorMatrix,
	InvalidArithmaticExpression,
	AssignmentToNonVariable,
}

impl std::error::Error for EvaluationError {}
impl std::fmt::Display for EvaluationError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NonexistantVar(var_name) => write!(f, "Variable {var_name} does not exist"),
			Self::InvalidArithmaticExpression => write!(f, "Invalid Arithmatic Expression"),
			Self::NoninvertibleDivisorMatrix => {
				write!(f, "Can't divide by a non-invertible matrix")
			},

			Self::AssignmentToNonVariable => {
				write!(f, "Can't assign to something other than a variable")
			},

			EvaluationError::NestedMatrices => write!(
				f,
				"Matrices with more than two dimensions are not supported, yet!"
			),

			EvaluationError::DimensionsMismatch(
				(lhs_width, lhs_height),
				(rhs_width, rhs_height),
			) => write!(
				f,
				"Dimentions Mismatch ({lhs_width}x{lhs_height} vs {rhs_width}x{rhs_height})"
			),
		}
	}
}
