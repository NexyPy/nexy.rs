use crate::components::comments::Comments;
use crate::posts::get_post;
use nexy::prelude::*;

#[page(revalidate = 30)]
pub async fn post(slug: String) -> Result<Page> {
    let Some(post) = get_post(&slug).await? else {
        return not_found();
    };

    Ok(Page::new(view! {
        <article>
            <h1>{post.title}</h1>
            <p>{post.excerpt}</p>
            <Comments post_id={post.id} client:visible />
        </article>
    })
    .metadata(Metadata::new(&post.title).description(&post.excerpt)))
}
