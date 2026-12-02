use nexy::prelude::*;

#[component]
pub fn Comments(post_id: u64) -> View {
    view! {
        <p class="text-sm" data-post={post_id.to_string()}>
            "Comments load in the browser."
        </p>
    }
}
