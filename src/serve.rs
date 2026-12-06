use clap::Parser;
use std::{fs, path::Path, println};

use crate::{generate::Generate, clean::Clean};

use warp::Filter;
use futures::future;
use tokio::time;
use std::time::Duration;
use local_ip_address::local_ip;

#[derive(Default, Parser)]
#[clap(version = "0.1.1", about = "start dev server", long_about = None)]
pub struct Serve {
    #[clap(default_value = ".")]
    site_path: String
}

impl Serve {
    pub async fn run(&self) {

        match fs::canonicalize(self.site_path.clone()) {
            Ok(real_path) => {
                let server_root = real_path.join("output");
    
                if !Path::exists(&server_root) {
                    Generate::from(real_path.as_path().to_str().unwrap()).run().await
                }
    
                let site = warp::get().and(warp::fs::dir(server_root));
    
                if let Ok(ip_address) = local_ip() {
                    println!("website viewable at {}:8080", ip_address);
                }
    
                let (_clean, _server) = future::join(warp::serve(site)
                .run(([0, 0, 0, 0], 8080)), refresh_output_folder()).await;
            },
            Err(error) => println!("{}", error)
        }
    }
    
}

async fn refresh_output_folder() {
    let refresh_output = tokio::task::spawn(async {
        let mut interval = time::interval(Duration::from_secs(10));

        loop {
            interval.tick().await;
            Clean::default().run().await;
            Generate::default().run().await;
        }
    });

    let _ = refresh_output.await;
}