use std::any::Any;

use tera::{Function, TeraResult};

use crate::{ Configuration, Page };

/// function to make getting post permalinks in templates easier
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

impl Function<TeraResult<String>> for Post {
    /**
     * call will produce the appropriate permalink for the site's configuration.
     * However, if the provided slug is not found, the string will be empty.
     */
    fn call(&self, kwargs: tera::Kwargs, _: &tera::State) -> TeraResult<String> {
        let slug = kwargs.get::<String>("slug")?;

        if let Some(slug) = slug {
            if let Some(post) = self.posts.iter().find(| post | post.metadata.slug == slug) {
                let mut url = self.config.url.to_string();

                if self.config.blog_path.is_empty() {
                    url.push_str(&format!("/{}/", self.config.blog_path));
                } else {
                    url.push_str("/");
                }

                let date_path = post.metadata.date_components()
                .join("/");

                url.push_str(&format!("posts/{}/{}", date_path, slug));

                Ok(url)
            } else {
                Ok(String::default())
            }
        } else {
            Ok(String::default())
        }
    }
}