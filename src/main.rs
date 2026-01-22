use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Configuration variables
    let mut append_mode = false;
    let mut file_paths = Vec::new();
    let mut has_arg_errors = false;

    // 1. Parse Arguments manually
    for arg in args.iter().skip(1) {
        if arg == "-a" || arg == "--append" {
            append_mode = true;
        } else if arg.starts_with("-") {
            eprintln!("tee: invalid option -- '{}'", arg);
            has_arg_errors = true;
        } else {
            file_paths.push(arg);
        }
    }

    if has_arg_errors {
        process::exit(1);
    }

    // 2. Open Files
    let mut files: Vec<File> = Vec::new();
    
    for path in file_paths {
        // Configure how we open the file
        let opts = OpenOptions::new()
            .write(true)
            .create(true)
            .append(append_mode)
            .truncate(!append_mode) // Truncate if NOT appending
            .open(path);

        match opts {
            Ok(file) => files.push(file),
            Err(e) => {
                // tee usually warns and continues if it can't open a file
                eprintln!("tee: {}: {}", path, e);
            }
        }
    }

    // 3. The IO Loop
    let stdin = io::stdin();
    let mut stdin_handle = stdin.lock(); // Lock for performance
    let mut stdout_handle = io::stdout(); // Stdout writes are buffered by default usually, but explicit lock is okay too.
    
    // 8KB buffer (standard size for many OS pipes)
    let mut buffer = [0; 8192]; 

    loop {
        match stdin_handle.read(&mut buffer) {
            Ok(0) => break, // End of File (EOF)
            Ok(n) => {
                let chunk = &buffer[..n];

                // Write to Standard Output
                if let Err(e) = stdout_handle.write_all(chunk) {
                    eprintln!("tee: error writing to stdout: {}", e);
                    break;
                }

                // Write to Files
                for file in &mut files {
                    if let Err(e) = file.write_all(chunk) {
                        eprintln!("tee: error writing to file: {}", e);
                        // We continue trying to write to other files even if one fails
                    }
                }
            }
            Err(e) => {
                eprintln!("tee: error reading stdin: {}", e);
                process::exit(1);
            }
        }
    }
}