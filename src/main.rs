use clap::Parser;
use rs_make::args::Args;
use rs_make::run;

fn main() {
    let args: Args = Args::parse();
    run(args);
}
