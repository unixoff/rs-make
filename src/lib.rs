pub mod args;
mod command;
mod config;

use std::path::Path;

use args::Args;

pub fn run(args: Args) {
    let path: &Path = Path::new(&args.file);

    let conf = config::parser(path);

    command::exec(conf.unwrap());
}
