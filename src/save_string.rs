use std::{fs::{ self, File }, io::{ Error, Write }, path::Path };

pub trait Save {
    fn save(&self, path: &str) -> Result<(), Error>;
}

impl Save for String {
    fn save(&self, path: &str) -> Result<(), Error> {
        let destination = Path::new(path).parent().unwrap();
        let _ = fs::create_dir_all(destination).unwrap();

        let mut output = File::create(path)?;

        match write!(output, "{}", self) {
            Ok(()) => Ok(()),
            Err(error) => Err(error)
        }
    }
}

impl Save for &str {
    fn save(&self, path: &str) -> Result<(), Error> {
        let destination = Path::new(path).parent().unwrap();
        let _ = fs::create_dir_all(destination).unwrap();
        
        let mut output = File::create(path)?;

        match write!(output, "{}", self) {
            Ok(()) => Ok(()),
            Err(error) => Err(error)
        }
    }
}