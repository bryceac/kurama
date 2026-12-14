use clap::Parser;
use std::fs::{ 
    self, create_dir_all,
};
use crate::{ Configuration, Store, archive::ArchiveType, permalink::{Post, Tag} };
use tera::{Function, Kwargs, State, Tera};
use rslug::Slugifier;

#[derive(Default, Parser)]
#[clap(version = "0.3.1", about = "build the website", long_about = None)]
pub struct Generate {
    #[clap(default_value = ".")]
    site_path: String
}

impl Generate {
    pub fn from(s: &str) -> Self {
        Self {
            site_path: s.to_owned()
        }
    }
    
    pub async fn run(&self) {
        match fs::canonicalize(&self.site_path) {
            Ok(root) => {
                let output_path = root.join("output");

                let store = Store::from(root.as_path().to_str().unwrap());
                let site_configuration = Configuration::from_file(root.join("config.json").as_path().to_str().unwrap()).expect("Could not load configuration");

                let post_permalink = Post::from(&site_configuration, &store.posts());
                let tag_permalink = Tag::from(&site_configuration, &store.tags());
    
                if !output_path.as_path().exists() {
                    if let Err(error) = create_dir_all(output_path.clone()) {
                        println!("{}", error)
                    }
                }

                let mut tera = Tera::default();

                tera.register_filter("date", tera_contrib::dates::date);
                tera.register_filter("slugify", | s: &str, _: Kwargs, _: &State | {
                    let slugify_with_underscore = Slugifier::new()
                    .separator("_");

                    slugify_with_underscore.slugify(s)
                });
                tera.register_function("post_permalink", move |kwargs: Kwargs, state: &State | post_permalink.call(kwargs, state));
                tera.register_function("tag_permalink", move |kwargs: Kwargs, state: &State| tag_permalink.call(kwargs, state));
                tera.load_from_glob(root.join("templates/*.html").as_path().to_str().unwrap()).expect("Something went wrong");
                tera.autoescape_on(Vec::<&str>::new());

                store.copy_assets(&output_path.as_path().to_str().unwrap());
    
                store.generate_pages(&site_configuration, &tera, &output_path.as_path().to_str().unwrap());

                if !store.posts().is_empty() {
                    let blog_path = if site_configuration.blog_path.is_empty() {
                        &format!("{}/posts", output_path.as_path().to_str().unwrap())
                    } else {
                        &format!("{}/{}/posts", output_path.as_path().to_str().unwrap(), site_configuration.blog_path)
                    };

                    store.generate_posts(&site_configuration, &tera, blog_path);
                    store.generate_archive(&site_configuration, &tera, "", ArchiveType::Blog, output_path.as_path().to_str().unwrap());
                    store.generate_tag_archives(&site_configuration, &tera, output_path.as_path().to_str().unwrap());

                    store.generate_feed(&site_configuration, "", output_path.as_path().to_str().unwrap());
                    store.generate_tag_feeds(&site_configuration, output_path.as_path().to_str().unwrap());
                }

                store.generate_sitemap(&site_configuration, output_path.as_path().to_str().unwrap());

                println!("Your site is now ready.")
            },
            Err(error) => println!("{}", error)
        }
    }
}

