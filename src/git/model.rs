#[derive(Debug)]
pub struct Commit {
    hash: String,
    parents: Vec<String>,
    author: String,
    time: String,
    message: String,
}


