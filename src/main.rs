use std::{collections::HashMap, path};
use std::path::PathBuf;
use clap::Parser;
use std::fs;
use walkdir::{DirEntry, WalkDir};

/// CLI tool for finding duplicate files in a directory.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The directory to search for duplicate files.
    #[arg(short, long, default_value = ".")]
    directory: String,

    #[arg(short, long, default_value = "1")]
    max_depth: usize,

    #[arg(short, long, default_value = "false")]
    skip_unauthorized: bool,
}

fn main() -> std::io::Result<()> {
    
    let args = Args::parse();

    let mut files_by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();

    println!("Searching for duplicates in directory: {}", args.directory);

    for entry in WalkDir::new(args.directory){
        let entry = if args.skip_unauthorized {
            match entry {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("Error accessing entry: {}", e);
                    continue;
                }
            }
        } else {
            entry?
        };

        // println!("{} at depth {}", entry.path().display(), entry.depth());
        if entry.depth() > args.max_depth {
            continue;
        }
        if entry.file_type().is_file() {
            let metadata = entry.metadata()?;
            let file_size = metadata.len();
            let path = entry.path().to_path_buf();

            files_by_size.entry(file_size).or_insert(Vec::new()).push(path);
        }
    }

    for (size, paths) in files_by_size {
        if paths.len() > 1 && size > 0 {
            println!("\nFound {} files with size {} bytes:", paths.len(), size);
            for path in paths {
                println!(" - {:?}", path);
            }
            // THIS is where you would call your hashing function in the next step!
        }
    }   

    Ok(())
}