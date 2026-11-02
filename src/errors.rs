#[derive(Debug)]
pub struct RuntimeError {
    pub line: usize,
    pub msg: String,
}