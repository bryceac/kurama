use regex::Regex;
use serde::{ Deserialize, Serialize };
use std::{collections::HashMap, fs::File, io::{ self, Read }, path::Path, sync::LazyLock };
use crate::{ Configuration, Metadata, shared::{permalink_for_post, permalink_for_tag}, taxonomy::Tag };
use yaml_front_matter::YamlFrontMatter;
use pulldown_cmark::{ html, Parser};
use tera::{ Context, Tera };

#[derive(Deserialize, Serialize, Eq, Clone)]
pub struct Page {
    pub metadata: Metadata,
    pub content: String
}

impl Page {
    pub fn from_file(f: &str) -> Result<Self, String> {
        match file_contents_from(f) {
            Ok(content) => {
                match YamlFrontMatter::parse::<Metadata>(&content) {
                    Ok(document) => {
                        Ok(Self {
                            metadata: document.metadata,
                            content: document.content
                        })
                    },
                    Err(error) => Err(format!("{}", error))
                }
            },
            Err(error) => Err(format!("{:?}", error))
        }
    }

    pub fn content_html(&self, config: &Configuration, site: &str, posts: &Vec<Page>) -> String {
        let mut content = self.content.replace("{{site}}", &config.url.to_string());

        if let Ok(legend) = legend(Path::new(site).join("interwiki.conf").as_path().to_str().unwrap()) {
            content = interwiki::parse(&content, &legend);
        }

        content = replace_post_shorthand(&content, config, posts);
        content = replace_tag_shorthand(&content, config);

        let parser = Parser::new(&content);

        let mut html_output = String::new();
        html::push_html(&mut html_output, parser);

        html_output
    }

    pub fn render(&self, config: &Configuration, templates: &Tera, feed: &str, root: &str, posts: &Vec<Page>) -> Result<String, String> {
        let output_url = format!("{}.html", self.metadata.slug);
    
        let mut context = Context::new();
        context.insert("site", &config);
        context.insert("feed_url", feed);
        context.insert("page", &self);
        context.insert("content", &self.content_html(config, root, posts));
        context.insert("output_file", &output_url);

        match self.metadata.date {
            Some(_) => {
                context.insert("prev_post", &self.prev_post(posts));
                context.insert("next_post", &self.next_post(posts));
                match templates.render("entry.html", &context) {
                    Ok(output) => Ok(format!("{:#}", output)),
                    Err(errors) => Err(format!("{}", errors))
                }
            },
            None => match templates.render("page.html", &context) {
                Ok(output) => Ok(format!("{:#}", output)),
                Err(errors) => Err(format!("{}", errors))
            }
        }
    }

    fn prev_post(&self, posts: &Vec<Page>) -> Option<Page> {
        if self != posts.first().unwrap() {
            if let Some(index) = posts.iter().position(|p| p == self) {
                Some(posts[index-1].clone())
            } else {
                None
            }
        } else {
            None
        }
    }

    fn next_post(&self, posts: &Vec<Page>) -> Option<Page> {
        if self != posts.last().unwrap() {
            if let Some(index) = posts.iter().position(|p| p == self) {
                Some(posts[index+1].clone())
            } else {
                None
            }
        } else {
            None
        }
    }  
}

impl PartialEq for Page {
    fn eq(&self, other: &Self) -> bool {
        self.metadata == other.metadata &&
        self.content == other.content
    }
}

fn file_contents_from(f: &str) -> Result<String, io::Error> {
    let mut file_content = String::new();
    File::open(f)?.read_to_string(&mut file_content)?;

    Ok(file_content)
}

fn legend(f: &str) -> Result<HashMap<String, String>, io::Error> {
    let content = file_contents_from(f)?;
    let mut legend = HashMap::new();
    let lines: Vec<String> = content.lines()
    .map(|l| l.to_owned())
    .collect();

    let values: Vec<Vec<String>> = lines.iter()
    .map(|line| line.split("|")
    .map(|p| p.to_owned())
    .collect::<Vec<String>>())
    .collect();

    for value in values {
        legend.insert(value[0].clone(), value[1].clone());
    }

    Ok(legend)
}

fn post_from_slug(slug: &str, posts: &Vec<Page>) -> Option<Page> {
    posts.iter().find(|p| p.metadata.slug == slug).cloned()
}

fn parse_post_shorthand(s: &str, config: &Configuration, posts: &Vec<Page>) -> String {
    if !s.starts_with("post") {
        return String::default();
    }

    let contents = s.split(":")
    .map(|value| value.to_owned())
    .collect::<Vec<String>>();

    let details = contents.last().unwrap()
    .split("|")
    .map(|s| s.trim().to_owned())
    .collect::<Vec<String>>();

    if let Some(post) = post_from_slug(&details[0], posts) {
        format!("<a href=\"{}\">{}</a>", permalink_for_post(&post, config), if details.len() > 1 {
            details[1].clone()
        } else {
            post.metadata.title
        })
    } else {
        String::default()
    }
}

fn regex() -> LazyLock<Regex> {
    LazyLock::new(|| Regex::new(r"\[(.*?)\]").unwrap())
}

fn replace_post_shorthand(s: &str, config: &Configuration, posts: &Vec<Page>) -> String {
    let mut output = String::default();

    if regex().is_match(s) {
        for m in regex().captures_iter(s) {
            output = match(output.clone(), parse_post_shorthand(&m[1], config, posts)) {
                (current, link) if current.is_empty() && !link.is_empty() => s.replace(&m[0], &link),
                (current, link) if !current.is_empty() && !link.is_empty() => current.replace(&m[0], &link),
                (current, link) if !current.is_empty() && link.is_empty() => current,
                _ => s.to_owned()
            }
        }
    } else {
        output = s.to_owned();
    }

    output
}

fn parse_tag_shorthand(s: &str, config: &Configuration) -> String {
    if !s.starts_with("tag") {
        return String::default();
    }

    let contents = s.split(":")
    .map(|value| value.to_owned())
    .collect::<Vec<String>>();

    let tag = Tag::from(s);

    let details = contents.last().unwrap()
    .split("|")
    .map(|s| s.trim().to_owned())
    .collect::<Vec<String>>();

    format!("<a href=\"{}\">{}</a>", permalink_for_tag(&tag, config), if details.len() > 1 {
        details[1].clone()
    } else {
        tag.name
    })
}

fn replace_tag_shorthand(s: &str, config: &Configuration) -> String {
    let mut output = String::default();

    if regex().is_match(s) {
        for m in regex().captures_iter(s) {
            output = match(output.clone(), parse_tag_shorthand(&m[1], config)) {
                (current, link) if current.is_empty() && !link.is_empty() => s.replace(&m[0], &link),
                (current, link) if !current.is_empty() && !link.is_empty() => current.replace(&m[0], &link),
                (current, link) if !current.is_empty() && link.is_empty() => current,
                _ => s.to_owned()
            }
        }
    } else {
        output = s.to_owned()
    }

    

    output
}