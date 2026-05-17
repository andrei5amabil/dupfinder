use std::{collections::HashMap, path, fs::File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use clap::Parser;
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

fn prefix_hash_file(path: &Path, buffer: &mut [u8]) -> io::Result<blake3::Hash> {
    let mut file = File::open(path)?;
    let bytes_read = file.read(buffer)?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(&buffer[..bytes_read]);
    Ok(hasher.finalize())
}

fn hash_file(path: &Path, buffer: &mut [u8]) -> io::Result<blake3::Hash> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    

    loop {
        let bytes_read = file.read(buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(hasher.finalize())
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

    let mut prefix_buffer = [0; 1024]; // 1KB buffer for prefix hashing
    let mut buffer = [0; 8192]; // 8KB buffer chunk

    for (size, paths) in files_by_size {
        if paths.len() > 1 && size > 0 {
            println!("\nFound {} files with size {} bytes:", paths.len(), size);

            let mut hash_map: HashMap<blake3::Hash, Vec<PathBuf>> = HashMap::new();

            for path in paths {
                println!(" - {:?}", path);
                let hash = prefix_hash_file(&path, &mut prefix_buffer)?;
                //println!("   Hash: {}", hash);
                hash_map.entry(hash).or_insert(Vec::new()).push(path);
            }

            for (hash, duplicate_paths) in hash_map {
                if duplicate_paths.len() > 1 {
                    println!("\n  Potential duplicates with hash {}:", hash);
                    for path in &duplicate_paths {
                        println!("   - {:?}", path);
                    }

                    let mut full_hash_map: HashMap<blake3::Hash, Vec<PathBuf>> = HashMap::new();

                    for path in duplicate_paths {
                        let full_hash = hash_file(&path, &mut buffer)?;
                        full_hash_map.entry(full_hash).or_insert(Vec::new()).push(path);
                    }

                    for (full_hash, final_duplicates) in full_hash_map {
                        if final_duplicates.len() > 1 {
                            println!("\n    Confirmed duplicates with full hash {}:", full_hash);
                            for path in final_duplicates {
                                println!("     - {:?}", path);
                            }
                        }
                    }
                }
            }
        }
    }   

    Ok(())
}