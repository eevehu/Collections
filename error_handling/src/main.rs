use std::{fs::File, io::{ErrorKind, Read}};

fn main() {
    let check_file = File::open("help.txt");
    
    //Checking the validity of the file
    let mut file = match check_file {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create_new("help.txt") {
                Ok(file) => file,
                Err(error) => panic!("The file could not be created {error}"),
            },
            _ => panic!("Nothing could be done! Error Type: {error}"),
        },
    };
    //Setting & Outputting the file

    let mut file_string = String::new();
    let _ = match File::read_to_string(&mut file, &mut file_string) {
        Ok(file) => file,
        Err(error) => panic!("*Uhoh error: {error}"),
    };
    println!("File: {file_string}");
}