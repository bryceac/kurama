use std::fs;

use clap::Parser;
use fs_extra::dir;

#[derive(Default, Parser)]
#[clap(version = "0.2", about = "deletes the output directory", long_about = None)]
pub struct Clean {
    #[clap(default_value = ".")]
    site_path: String
}

impl Clean {
    pub fn from(s: &str) -> Self {
        Self {
            site_path: s.to_owned()
        }
    }

    pub async fn run(&self) {
        match fs::canonicalize(&self.site_path) {
            Ok(real_path) => if let Err(error) = dir::remove(real_path.join("output")) {
                println!("{}", error)
        },
            Err(error) => println!("{}", error)
        }
    }
}