use std::fs;
mod hash;
mod storage;

fn main() {
    //Read the file
    let file_content = fs::read_to_string("./files/file");

    //Convert file content to read line by line
    let mut lines: Vec<String> = file_content
        .unwrap()
        .split("\n")
        .map(String::from)
        .collect();

    // Find index of empty string in the lines vector
    let to_remove: Vec<_> = lines
        .iter()
        .enumerate()
        .filter(|&(_, val)| val.is_empty())
        .map(|(index, _)| index)
        .collect();
    // Delete empty lines from the vector using drain
    for index in to_remove.into_iter().rev() {
        lines.drain(index..index + 1);
    }
    let plaintext = "helloworld";
    let password = "pass";
    hash::hash_password(lines);
    // println!("", storage::encrypt_password(password.as_bytes() , plaintext.as_bytes());
    let encrypt = storage::encrypt_password(password.as_bytes(), plaintext.as_bytes());
    println!("{}", encrypt);
}
