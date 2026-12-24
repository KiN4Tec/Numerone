use {
	crate::{engine::Engine, lexer::Lexer, parser::Parser},
	anyhow::Result,
	reedline::{Prompt, Reedline, Signal, ValidationResult, Validator},
};

pub struct Repl {
	is_running: bool,
	engine: Engine,
}

impl Repl {
	pub fn new() -> Self {
		Repl {
			is_running: false,
			engine: Engine::new(),
		}
	}

	pub fn run(&mut self) -> Result<()> {
		let mut reader = Reedline::create()
			.with_validator(Box::new(BlockValidator))
			.use_bracketed_paste(true);

		let prompt = SmallPrompt {};

		println!("\nNumerone V{}", env!("CARGO_PKG_VERSION"));

		self.is_running = true;
		while self.is_running {
			match reader.read_line(&prompt)? {
				Signal::CtrlD => self.is_running = false,
				Signal::Success(input) => match self.on_prompt(&input) {
					Ok(()) => {},
					Err(e) => eprintln!("\n{e}"),
				},
				_ => {},
			}
		}

		println!("\nGoodbye!");
		std::io::Write::flush(&mut std::io::stdout())?;
		Ok(())
	}

	fn on_prompt(&mut self, input: &str) -> Result<()> {
		if input.trim() == "exit" {
			self.is_running = false;
			return Ok(());
		}

		if input.trim().is_empty() {
			return Ok(());
		}

		let lexer = Lexer::new(input.chars());
		let parsed_prompt = Parser::new(lexer).parse();
		self.engine.evaluate(parsed_prompt?)?;

		Ok(())
	}
}

#[derive(PartialEq)]
enum Delimiter {
	Paren,   // ( ... )
	Bracket, // [ ... ]
	If,      // if ... endif
}

struct BlockValidator;

impl Validator for BlockValidator {
	fn validate(&self, line: &str) -> ValidationResult {
		// Returns `ValidationResult::Complete` upon a mismatch so the parser can throw a syntax error

		let mut stack = Vec::new();
		let mut chars = line.chars().peekable();

		while let Some(ch) = chars.next() {
			match ch {
				// // Skip double-quoted string literals (handles \" escapes)
				// '"' => {
				// 	while let Some((_, c)) = chars.next() {
				// 		if c == '\\' {
				// 			chars.next(); // Skip escaped character
				// 		} else if c == '"' {
				// 			break;
				// 		}
				// 	}
				// },

				// Opening delimiters
				'(' => stack.push(Delimiter::Paren),
				'[' => stack.push(Delimiter::Bracket),

				// Closing delimiters
				')' => {
					if stack.pop() != Some(Delimiter::Paren) {
						return ValidationResult::Complete;
					}
				},
				']' => {
					if stack.pop() != Some(Delimiter::Bracket) {
						return ValidationResult::Complete;
					}
				},

				// Identifier / Keyword check (`if` and `endif`)
				c if c.is_ascii_alphabetic() || c == '_' => {
					let mut ident = String::from(c);

					while let Some(&next_ch) = chars.peek()
						&& (next_ch.is_ascii_alphanumeric() || next_ch == '_')
					{
						ident.push(chars.next().unwrap());
					}

					match ident.as_str() {
						"if" => stack.push(Delimiter::If),
						"endif" => {
							if stack.pop() != Some(Delimiter::If) {
								return ValidationResult::Complete;
							}
						},
						_ => continue,
					}
				},

				_ => {},
			}
		}

		if stack.is_empty() {
			ValidationResult::Complete
		} else {
			ValidationResult::Incomplete
		}
	}
}

struct SmallPrompt;

use std::borrow::Cow;

impl Prompt for SmallPrompt {
	fn render_prompt_left(&self) -> Cow<'_, str> {
		Cow::Borrowed("\nnumerone")
	}

	fn render_prompt_right(&self) -> Cow<'_, str> {
		Cow::Borrowed("")
	}

	fn render_prompt_indicator(&self, _prompt_mode: reedline::PromptEditMode) -> Cow<'_, str> {
		Cow::Borrowed(" > ")
	}

	fn render_prompt_multiline_indicator(&self) -> Cow<'_, str> {
		Cow::Borrowed(" ... ")
	}

	fn render_prompt_history_search_indicator(
		&self,
		_history_search: reedline::PromptHistorySearch,
	) -> Cow<'_, str> {
		Cow::Borrowed(" > ")
	}
}
