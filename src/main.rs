use std::{
    env,
    io::{self, Error, Write},
    process::Command,
};

fn sh_read_line() -> Result<Option<String>, Error> {
    let mut input = String::new();

    if io::stdin().read_line(&mut input)? == 0 {
        return Ok(None);
    };

    let input = input.trim();

    Ok(Some(input.to_owned()))
}

fn sh_parse_line(input: &str) -> Vec<&str> {
    input.split_ascii_whitespace().collect::<Vec<&str>>()
}

fn sh_launch(args: &[&str]) {
    let mut cmd = Command::new(args[0]);

    if args.len() > 1 {
        cmd.args(&args[1..]);
    }

    match cmd.status() {
        Ok(status) => {
            if !status.success() {
                eprintln!("sh: command exited with non-zero status");
            }
        }
        Err(e) => eprintln!("sh: {:?}", e),
    }
}

/* BUILTINS */
// A shell needs builtins like ch, exit, help, etc... most commands a shell executes are programs, but not all
// Some are built right into the shell
// e.g "cd"

fn sh_cd(args: &[&str]) {
    if args.len() < 2 {
        eprintln!("sh: expected an argument to 'cd'");
        return;
    }

    if let Err(e) = env::set_current_dir(args[1]) {
        eprintln!("sh: {:?}", e);
    }
}

/* BUILTINS */

fn sh_execute(args: &[&str]) {
    match args[0] {
        "cd" => sh_cd(args),
        _ => sh_launch(args),
    }
}

fn main() {
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        // read line from stdin
        let input = match sh_read_line() {
            Ok(Some(data)) => data,
            Ok(None) => {
                // EOF: print a newline so the terminal prompt isn't left mid-line
                println!();
                break;
            }
            Err(e) => {
                eprintln!("sh: {:?}", e);
                continue;
            }
        };

        if input.is_empty() {
            continue;
        }

        // parse arguments
        let args = sh_parse_line(&input);

        // execute
        if args.is_empty() {
            continue;
        }

        sh_execute(&args)
    }
}
