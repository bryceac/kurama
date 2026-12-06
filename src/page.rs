use serde::{ Deserialize, Serialize };
use std::{collections::HashMap, fs::File, io::{ self, Read }, path::Path, sync::LazyLock };
use crate::{ Configuration,  
    Metadata };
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

    pub fn content_html(&self, config: &Configuration, site: &str) -> String {
        let mut content = self.content.replace("{{site}}", &config.url.to_string());

        if let Ok(legend) = legend(Path::new(site).join("interwiki.conf").as_path().to_str().unwrap()) {
            content = interwiki::parse(&content, &legend);
        }

        let parser = Parser::new(&content);

        let mut html_output = String::new();
        html::push_html(&mut html_output, parser);

        html_output
    }

    pub fn render(&self, config: &Configuration, templates: &LazyLock<Tera>, feed: &str, root: &str) -> Result<String, String> {
        let output_url = format!("{}.html", self.metadata.slug);
    
        let mut context = Context::new();
        context.insert("site", &config);
        context.insert("feed_url", feed);
        context.insert("page", &self);
        context.insert("content", &self.content_html(config, root));
        context.insert("output_file", &output_url);

        match self.metadata.date {
            Some(_) => match templates.render("entry.html", &context) {
                Ok(output) => Ok(format!("{:#}", output)),
                Err(errors) => Err(format!("{}", errors))
            },
            None => match templates.render("page.html", &context) {
                Ok(output) => Ok(format!("{:#}", output)),
                Err(errors) => Err(format!("{}", errors))
            }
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