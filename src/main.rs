use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use cli_sort::{Algorithm, SortOptions, sort_lines};

#[derive(Copy, Clone, Debug, ValueEnum)]
enum AlgoArg {
    Standard,
    Merge,
    Quick,
    Heap,
    Random,
}

impl From<AlgoArg> for Algorithm {
    fn from(a: AlgoArg) -> Self {
        match a {
            AlgoArg::Standard => Algorithm::Standard,
            AlgoArg::Merge => Algorithm::Merge,
            AlgoArg::Quick => Algorithm::Quick,
            AlgoArg::Heap => Algorithm::Heap,
            AlgoArg::Random => Algorithm::Random,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "cli-sort",
    version,
    about = "Sort lines of text files or standard input"
)]
struct Cli {
    /// Output only the first of an equal run
    #[arg(short = 'u', long = "unique")]
    unique: bool,

    /// Reverse the result of comparisons
    #[arg(short = 'r', long = "reverse")]
    reverse: bool,

    /// Compare according to string numerical value
    #[arg(short = 'n', long = "numeric-sort")]
    numeric: bool,

    /// Fold lower case to upper case characters
    #[arg(short = 'f', long = "ignore-case")]
    ignore_case: bool,

    /// Sort by 1-based column index
    #[arg(short = 'k', long = "key")]
    key: Option<usize>,

    /// Field delimiter for -k
    #[arg(short = 't', long = "field-separator")]
    delimiter: Option<char>,

    /// Sorting algorithm to use
    #[arg(long = "algo", value_enum, default_value_t = AlgoArg::Standard)]
    algo: AlgoArg,

    /// Random hash-based sort
    #[arg(short = 'R', long = "random-sort")]
    random: bool,

    /// Input files (reads stdin when omitted or '-')
    files: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let opts = SortOptions {
        unique: cli.unique,
        reverse: cli.reverse,
        numeric: cli.numeric,
        ignore_case: cli.ignore_case,
        key_field: cli.key,
        delimiter: cli.delimiter,
        algorithm: if cli.random {
            Algorithm::Random
        } else {
            cli.algo.into()
        },
    };

    let inputs = if cli.files.is_empty() {
        vec!["-".to_string()]
    } else {
        cli.files
    };
    let mut lines = Vec::new();

    for path in &inputs {
        let read_res: io::Result<()> = if path == "-" {
            let stdin = io::stdin();
            read_lines(stdin.lock(), &mut lines)
        } else {
            File::open(path).and_then(|f| read_lines(BufReader::new(f), &mut lines))
        };
        if let Err(err) = read_res {
            eprintln!("cli-sort: {path}: {err}");
            return ExitCode::FAILURE;
        }
    }

    sort_lines(&mut lines, opts);

    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    for line in &lines {
        if let Err(err) = writeln!(writer, "{line}") {
            if err.kind() == io::ErrorKind::BrokenPipe {
                return ExitCode::SUCCESS;
            }
            eprintln!("cli-sort: write error: {err}");
            return ExitCode::FAILURE;
        }
    }
    let _ = writer.flush();
    ExitCode::SUCCESS
}

fn read_lines<R: BufRead>(mut reader: R, out: &mut Vec<String>) -> io::Result<()> {
    let mut buf = String::new();
    loop {
        buf.clear();
        let n = reader.read_line(&mut buf)?;
        if n == 0 {
            break;
        }
        out.push(buf.trim_end_matches(&['\r', '\n'][..]).to_string());
    }
    Ok(())
}
