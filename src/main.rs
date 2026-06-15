use std::env;
use std::path::Path;
use std::process;

fn usage() -> &'static str {
    "dstat a.txt b.txt\n\nCompare two UTF-8 text files and print line additions, removals, and unchanged counts.\n\nOptions:\n  -h, --help  Show this help.\n"
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 1 && (args[0] == "-h" || args[0] == "--help") {
        print!("{}", usage());
        return Ok(());
    }

    if args.len() != 2 {
        return Err(format!("expected two file paths\n\n{}", usage()));
    }

    let stats = dstat::compare_files(Path::new(&args[0]), Path::new(&args[1]))
        .map_err(|error| format!("could not read input: {error}"))?;
    print!("{}", dstat::report::render(&args[0], &args[1], &stats));
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(error) = run(&args) {
        eprintln!("dstat: {error}");
        process::exit(1);
    }
}
