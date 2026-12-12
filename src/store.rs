use std::{ collections::HashSet, fs, path::{ Path, PathBuf }, println };
use fs_extra::dir;
use jfeed::{Item, Dates, Author, Content, Feed, FeedVersion };
use walkdir::WalkDir;
use crate::{ Archive, ArchiveType, Page, Configuration, Save, Paginator, PaginationMethod, Taxonomy, Tag };
use tera::Tera;
use http::Uri;

pub struct Store {
    site_path: String
}

impl Store {
    pub fn from(site_path: &str) -> Self {
        Self {
            site_path: site_path.to_owned()
        }
    }

    pub fn copy_assets(&self, p: &str) {
        println!("copying assets...");
        let site_path = Path::new(&self.site_path);
        let output_path = site_path.join(p);
        let assets = site_path.join("assets");
        if let Ok(assets) = fs::read_dir(assets) {
            for item in assets {
                if let Ok(entry) = item {
                    let path = PathBuf::from(entry.path());
    
                    let mut directory_copy_options = dir::CopyOptions::new();
                    directory_copy_options.copy_inside = true;
                    directory_copy_options.overwrite = true;
    
                    if path.is_dir() {
                        if let Err(error) = dir::copy(&path, output_path.join(&path.as_path().file_stem().unwrap()), &directory_copy_options) {
                            println!("{}", error)
                        }
                    }
                }
            }
        }
    }

    fn retrieve_pages(&self) -> Vec<Page> {
        let mut pages: Vec<Page> = vec![];

        /* if let Ok(files) = fs::read_dir(Path::new(&self.site_path).join("content")) {
            for item in files {
                if let Ok(entry) = item {
                   if entry.path().is_dir() {
                        pages_in_directory(&mut pages, &entry.path())
                   } else {
                        if let Some(file_path) = entry.path().to_str() {
                            if let Ok(page) = Page::from_file(file_path) {
                                pages.push(page);
                            }
                        }
                   }
                }
            }
        } */

        let walker = WalkDir::new(Path::new(&self.site_path).join("content"))
        .into_iter()
        .filter_entry(|e| !e.is_hidden())
        .filter_map(|e| Result::ok(e));

        for entry in walker {
            if entry.path().is_file() {
                if let Ok(page) = Page::from_file(entry.path().to_str().unwrap()) {
                    pages.push(page);
                }
            }
        }

        pages
    }

    pub fn pages(&self) -> Vec<Page> {
        self.retrieve_pages()
        .into_iter()
        .filter(|p| p.metadata.date.is_none())
        .collect()
    }

    pub fn posts(&self) -> Vec<Page> {
        let mut stored: Vec<Page> = self.retrieve_pages()
        .into_iter()
        .filter(|p| p.metadata.date.is_some())
        .collect();

        stored.sort_by_key(|p| p.metadata.date.unwrap());
        stored.reverse();
        stored
    }

    pub fn tags(&self) -> Vec<Tag> {
        let mut results: HashSet<Tag> = HashSet::new();

        for post in self.posts() {
            if post.metadata.tags.is_empty() {
                continue;
            }

            for tag in post.metadata.tags {
                results.insert(tag.clone());
            }
        }

        results.into_iter().collect()
    }

    pub fn posts_for_tag(&self, t: &Tag) -> Vec<Page> {
        self.posts().into_iter()
        .filter(|p| p.metadata.tags.contains(t))
        .collect()
    }

    pub fn generate_pages(&self, config: &Configuration, templates: &Tera, p: &str) {
        let output_path = Path::new(p);
        let feed = feed_url(config, "", 1);
        for (index, page) in self.pages().iter().enumerate() {
            println!("Attempting to create page {} of {}", index+1, self.pages().len());
            if config.blog_path.is_empty() && !self.posts().is_empty() && page.metadata.slug == "index" {
                println!("Skipping this file because index.html is not allowed here.");
                continue;
            }

            match page.metadata.slug.clone() {
                p if p.starts_with("posts/") => {
                    println!("This directory is reserved for posts, so this file is being skipped.");
                    continue;
                },
                p if p.starts_with("tags/") => {
                    println!("This directory is reserved for tags, so this file is being skipped.");
                    continue;
                },
                p if !config.blog_path.is_empty() && p.starts_with(&format!("{}/", config.blog_path)) => {
                    println!("This directory has been reserved for your news feed and/or blog, so this file is being skipped.");
                    continue;
                },
                _ => {}
            }
            
            match page.render(config, templates, &feed, &self.site_path) {
                Ok(html) => {
                    let output_file = format!("{}.html", page.metadata.slug);
    
                    let file_path = output_path.join(output_file);
    
                    if let Err(error) = html.save(file_path.to_str().unwrap()) {
                        println!("{}", error)
                    }
                },
                Err(error) => println!("{}", error)
            }
        }
    }
    
    pub fn generate_posts(&self, config: &Configuration, templates: &Tera, p: &str) {
        let output_path = Path::new(p);
        let feed = feed_url(config, "", 1);

        for (index, post) in self.posts().iter().enumerate() {
            println!("Attempting to create post {} of {}", index+1, self.posts().len());
            match post.render(config, templates, &feed, &self.site_path) {
                Ok(html) => {
                    let output_file = format!("{}.html", post.metadata.slug);
    
                    let post_dir = output_path
                    .join("posts")
                    .join(post.metadata.date_components()[0].clone())
                    .join(post.metadata.date_components()[1].clone())
                    .join(post.metadata.date_components()[2].clone());

                    let file_path = post_dir.clone().join(output_file);

                    if let Err(error) = html.save(file_path.to_str().unwrap()) {
                        println!("{}", error);
                    }
                },
                Err(error) => println!("{}", error)
            }
        }
    }

    pub fn generate_archive(&self, config: &Configuration, templates: &Tera, name: &str, t: ArchiveType, p: &str) {
        if !config.blog_path.is_empty() && config.blog_name.is_empty() {
            println!("Blog name must be provided if a path is specified.");
            return;
        }

        if name.is_empty() && t != ArchiveType::Blog {
            panic!("name cannot be empty for nonblog archive");
        }

        let tag = Tag::from(name);
        let tag_slug = tag.slug();

        let paginator = match t {
            ArchiveType::Tag => Paginator::from(&self.posts_for_tag(&tag), config.items_per_page),
            _ => Paginator::from(&self.posts(), config.items_per_page)
        };

        let output_path = Path::new(p);

        let mut archive: Archive = match t {
            ArchiveType::Tag => Archive::from_tag(&tag),
            _ => Archive::default()
        };

        for page in 1..=paginator.page_count() {
            println!("attempting to create page {} of the {}-page archive.", page, paginator.page_count());
            archive.page = page;

            let feed = feed_url(config, &tag.slug(), page);

            match archive.render(config, templates, &paginator, &feed) {
                Ok(html) => write_archive(&html, config, page, output_path, &tag_slug),
                Err(error) => println!("{}", error),
            }
        }
    }

    pub fn generate_tag_archives(&self, config: &Configuration, templates: &Tera, p: &str) {
        for tag in self.tags() {
            println!("attempting to create archive for tag '{}'", tag);
            self.generate_archive(config, templates, &tag.name, ArchiveType::Tag, p)
        }
    }

    pub fn generate_feed(&self, config: &Configuration, name: &str, p: &str) {

        let tag = if !name.is_empty() {
            Some(Tag::from(name))
        } else {
            None
        };

        let order_dir = if let Some(tag) = tag.clone() {
            tag.slug()
        } else {
            String::default()
        };

        let tag_name = if let Some(tag) = tag.clone() {
            tag.name
        } else {
            String::default()
        };

        let paginator = if let Some(tag) = tag.clone() {
            Paginator::from(&self.posts_for_tag(&tag), config.items_per_page)
        } else {
            Paginator::from(&self.posts(), config.items_per_page)
        };
        
        let output_dir = Path::new(p);

        for page in 1..=paginator.page_count() {
            println!("attempting to create page {} of the {}-page feed.", page, paginator.page_count());

            let mut feed_builder = Feed::builder();
            feed_builder.set_version(&FeedVersion::JSONFeed1_1);
            if let Some(tag) = tag.clone() {
                if !config.blog_path.is_empty() {
                    feed_builder.set_home_page(&format!("{}/{}/tags/{}", config.url.clone(), config.blog_path, tag.slug()));
                } else {
                    feed_builder.set_home_page(&format!("{}/tags/{}", config.url.clone(), tag.slug()));
                }
            } else {
                feed_builder.set_home_page(&format!("{}", config.url.clone()));
            }
            
            let url = feed_url(config, &order_dir, page);
            
            feed_builder.set_title(&feed_title(config, &tag_name, page));
            
            feed_builder.set_url(&url);

            if page < paginator.page_count()  {
                feed_builder.set_next_url(&feed_url(config, &order_dir, page+1));
            }

            for post in paginator.page(page) {
                feed_builder.add_item(&post_to_item(&post, config, &self.site_path));
            }

            let file_path = output_dir.join(feed_output_path(config, &order_dir, page));

            match feed_builder.build() {
                Ok(feed) => {
                    if let Err(_) = feed.to_string().expect("Unable to create feed").save(file_path.to_str().unwrap()) {
                        println!("{} could not be created", file_path.to_str().unwrap());
                    }
                },
                Err(error) => println!("{}", error)
            }
        }
    }

    pub fn generate_tag_feeds(&self, config: &Configuration, p: &str) {
        for tag in self.tags() {
            println!("attempting to create feed for tag '{}'", tag);
            self.generate_feed(config, &tag.name, p);
        }
    }

    pub fn generate_sitemap(&self, config: &Configuration, path: &str) {
        let mut map_links: Vec<String> = vec![];
        let output_dir = Path::new(path);

        let base_url = if config.url.scheme().is_none() {
            format!("http:{}", config.url)
        } else {
            config.url.to_string()
        };

        // retrieve main links
        match (config.links.clone(), config.sections.clone()) {
            (links, sections) if links.is_empty() => for section in sections {
                for link in section.links {
                    if link.url.contains("mai&#108;&#116;o") || link.url.contains("mailto:") {
                        continue;
                    }

                    let map_link = if link.url != "index.html" && link.url != "/" {
                        format!("{}/{}", base_url, link.url)
                    } else {
                        format!("{}/", base_url)
                    };

                    map_links.push(map_link);
                }
            },
            (links, sections) if sections.is_empty() => for link in links {
                if link.url.contains("mai&#108;&#116;o") || link.url.contains("mailto:") {
                    continue;
                }

                let map_link = if link.url != "index.html" && link.url != "/" {
                    format!("{}/{}", base_url, link.url)
                } else {
                    format!("{}/", base_url)
                };

                map_links.push(map_link);
            },
            (links, sections) => {
                for section in sections {
                    for link in section.links {
                        if link.url.contains("mai&#108;&#116;o") || link.url.contains("mailto:") {
                            continue;
                        }
    
                        let map_link = if link.url != "index.html" && link.url != "/" {
                            format!("{}/{}", base_url, link.url)
                        } else {
                            format!("{}/", base_url)
                        };
    
                        map_links.push(map_link);
                    }
                }

                for link in links {
                    if link.url.contains("mai&#108;&#116;o") && link.url.contains("mailto:") {
                        continue;
                    }

                    let map_link = if link.url != "index.html" || link.url != "/" {
                        format!("{}/{}", base_url, link.url)
                    } else {
                        format!("{}/", base_url)
                    };

                    map_links.push(map_link);
                }
            }
        }

        // retrieve posts
        for post in self.posts() {
            if let Ok(permalink) = permalink_for_post(&post, config).parse::<Uri>() {
                let map_link = if permalink.scheme().is_none() {
                    format!("http:{}", permalink)
                } else {
                    permalink.to_string()
                };

                map_links.push(map_link)
            }
        }

        // retrieve tags
        for tag in self.tags() {
            if let Ok(permalink) = permalink_for_tag(&tag, config).parse::<Uri>() {
                let map_link = if permalink.scheme().is_none() {
                    format!("http:{}", permalink)
                } else {
                    permalink.to_string()
                };

                map_links.push(map_link)
            }
        } 

        let file_path = output_dir.join("sitemap.txt");

        write_sitemap(&map_links, &file_path.to_str().unwrap());
    }
}

fn write_archive(content: &str, config: &Configuration, page: usize, output_dir: &Path, order_dir: &str) {
    match config.pagination_method {
        PaginationMethod::File => if !config.blog_path.is_empty() {
            let archive_dir = output_dir.join(&config.blog_path);

            let output_file = if page > 1 {
                format!("index{}.html", page)
            } else {
                "index.html".to_owned()
            };

            let file_path = if !order_dir.is_empty() {
                archive_dir.join("tags").join(order_dir).join(output_file)
            } else {
                archive_dir.join(output_file)
            };

            if let Err(error) = content.save(file_path.to_str().unwrap()) {
                println!("{}", error);
            }
        } else {
            let output_file = if page > 1 {
                format!("index{}.html", page)
            } else {
                "index.html".to_owned()
            };

            let file_path = if !order_dir.is_empty() {
                output_dir.join("tags").join(order_dir).join(output_file)
            } else {
                output_dir.join(output_file)
            };

            if let Err(error) = content.save(file_path.to_str().unwrap()) {
                println!("{}", error);
            }
        },
        PaginationMethod::Dir => if !config.blog_path.is_empty() {
            let archive_dir = output_dir.join(&config.blog_path);
            let output_file = "index.html".to_owned();

            let file_path = if page > 1 {
                if !order_dir.is_empty() {
                    archive_dir.join("tags").join(order_dir).join(format!("{}", page)).join(output_file)
                } else {
                    archive_dir.join(format!("{}", page)).join(output_file)
                }
            } else {
                if !order_dir.is_empty() {
                    archive_dir.join("tags").join(order_dir).join(output_file)
                } else {
                    archive_dir.join(output_file)
                }
            };

            if let Err(error) = content.save(file_path.to_str().unwrap()) {
                println!("{}", error);
            }
        } else {
            let output_file = "index.html".to_owned();

            let file_path = if page > 1 {
                if !order_dir.is_empty() {
                    output_dir.join("tags").join(order_dir).join(format!("{}", page)).join(output_file)
                } else {
                    output_dir.join(format!("{}", page)).join(output_file)
                }
            } else {
                if !order_dir.is_empty() {
                    output_dir.join("tags").join(order_dir).join(output_file)
                } else {
                    output_dir.join(output_file)
                }
            };

            if let Err(error) = content.save(file_path.to_str().unwrap()) {
                println!("{}", error);
            }
        }
    }
}

fn write_sitemap(links: &Vec<String>, path: &str) {
    let content: String = links.iter().map(|l| format!("{}\r\n", l))
    .collect();

    if let Err(error) = content.save(path) {
        println!("{}", error)
    }
}

fn permalink_for_post(post: &Page, config: &Configuration) -> String {

    let path = if !config.blog_path.is_empty() {
        format!("{}/posts/{}/{}/{}/{}.html", config.blog_path, 
        post.metadata.date_components()[0], 
        post.metadata.date_components()[1], 
        post.metadata.date_components()[2], 
        post.metadata.slug)
    } else {
        format!("posts/{}/{}/{}/{}.html", post.metadata.date_components()[0], 
        post.metadata.date_components()[1], 
        post.metadata.date_components()[2], 
        post.metadata.slug)
    };

    let mut site_url = format!("{}", config.url);
    site_url.push_str(&format!("/{}", path));
    site_url
}

fn permalink_for_tag(t: &Tag, config: &Configuration) -> String {
    let path = if !config.blog_path.is_empty() {
        format!("{}/tags/{}", config.blog_path, t.slug())
    } else {
        format!("tags/{}", t.slug())
    };

    let mut site_url = format!("{}", config.url);
    site_url.push_str(&format!("/{}", path));
    site_url
}

fn feed_title(config: &Configuration, name: &str, page: usize) -> String {
    let title = match (name, config.blog_name.clone()) {
        (n, bn) if n.is_empty() => bn.clone(),
        (n, bn) if bn.is_empty() => n.to_owned(),
        (n, bn) if !n.is_empty() && !bn.is_empty() => n.to_owned(),
        _ => config.name.clone()
    };

    if page > 1 {
        format!("{} ({})", title, page)
    } else {
        format!("{}", title)
    }
}

fn feed_url(config: &Configuration, order_dir: &str, page: usize) -> String {
    let path = feed_output_path(config, order_dir, page);
    let mut site_url = format!("{}", config.url);
    site_url.push_str(&format!("/{}", path));
    site_url
}

fn post_to_item(post: &Page, config: &Configuration, root: &str) -> Item {
    let permalink = permalink_for_post(post, config);

    let dates = Dates::builder()
    .set_published(&post.metadata.date.unwrap().to_rfc3339())
    .build().unwrap();

    let author = Author::builder()
    .set_name(&config.author)
    .build().unwrap();

    let content = Content::builder()
    .set_html(&post.content_html(config, root))
    .build().unwrap();


    Item::builder()
    .set_id(&permalink)
    .set_url(&permalink)
    .set_title(&post.metadata.title)
    .set_dates(&dates)
    .add_author(&author)
    .set_content(&content)
    .build().unwrap()
}

fn feed_output_path(config: &Configuration, order_dir: &str, page: usize) -> String {
    let mut path = if !config.blog_path.is_empty() {
        config.blog_path.clone()
    } else {
        String::default()
    };

    if !order_dir.is_empty() {
        if !path.is_empty() {
            path.push_str("/");
        }

        path.push_str(&format!("tags/{}/", order_dir));
    }

    let feed = match config.pagination_method {
        PaginationMethod::File => if page > 1 {
            format!("feed{}.json", page)
        } else {
            "feed.json".to_owned()
        },
        PaginationMethod::Dir => if page > 1 {
            format!("{}/feed.json", page)
        } else {
            "feed.json".to_owned()
        }
    };

    path.push_str(&feed);
    path
}