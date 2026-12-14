use crate::{ Configuration, Page };

pub struct Post {
    config: Configuration,
    posts: Vec<Page>
}

impl Post {
    pub fn from(config: &Configuration, posts: &Vec<Page>) -> Self {
        Self {
            config: config.clone(),
            posts: posts.clone()
        }
    }
}