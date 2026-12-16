use crate::{ Page, Tag, Configuration, taxonomy::Taxonomy };

pub fn permalink_for_post(post: &Page, config: &Configuration) -> String {
  let mut url = config.url.to_string();

  if !config.blog_path.is_empty() {
    url.push_str(&format!("/{}/", config.blog_path));
  } else {
    url.push_str("/");
  }

  let date_path = post.metadata.date_components()
  .join("/");

  url.push_str(&format!("posts/{}/{}.html", date_path, post.metadata.slug));

  url
}

pub fn permalink_for_tag(tag: &Tag, config: &Configuration) -> String {
  let mut url = config.url.to_string();

  if !config.blog_path.is_empty() {
      url.push_str(&format!("/{}/", config.blog_path));
  } else {
      url.push_str("/");
  }

  url.push_str(&format!("tags/{}/", tag.slug()));
  url
}
