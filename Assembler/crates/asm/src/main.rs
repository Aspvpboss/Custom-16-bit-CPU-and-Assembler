use asm_core::error::*;
use std::process::ExitCode;
use asm_core::debug::PEAK_ALLOC;


pub fn main() -> ExitCode{

    if let Err(errors) = run(){
        for error in errors {
            println!("{}", error);
        }

        return ExitCode::FAILURE;
    };    
    
    println!("Peak heap usage: {} bytes", PEAK_ALLOC.peak_usage());

    return ExitCode::SUCCESS;
}


fn run() -> Result<(), Vec<AsmError>>{

    let user_args = asm_cli::run()?;
    asm_pass_one::run(&user_args)?;
    asm_pass_two::run()?;

    Ok(())
}