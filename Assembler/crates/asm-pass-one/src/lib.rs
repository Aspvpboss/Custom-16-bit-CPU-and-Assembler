pub mod preprocessor;
pub mod lexical_analysis;

use asm_core::error::*;
use asm_cli::user_args::*;
use asm_core::debug::PEAK_ALLOC;

pub fn run(user_args: &UserArgs) -> Result<(), Vec<AsmError>>{

    let preprocessed_string = preprocessor::run(user_args)?;
    println!("Peak heap usage: {} bytes", PEAK_ALLOC.peak_usage());
    println!("Preprocessor current heap: {} bytes", PEAK_ALLOC.current_usage());
    lexical_analysis::run(preprocessed_string, user_args);
    println!("Peak heap usage: {} bytes", PEAK_ALLOC.peak_usage());
    println!("Lexical Analysis current heap: {} bytes", PEAK_ALLOC.current_usage());

    Ok(())
}
