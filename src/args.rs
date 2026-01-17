use clap::Parser;

#[derive(Parser, Debug)]
pub struct Args {
    /// Read FILE as a makefile
    #[arg(required = true)]
    pub file: String,
}
