# Nexy for Rust

Nexy for Rust runs a Nexy project as a Rust binary, with the same file routes, layouts and islands, on Axum and Tokio.

Status: this repository holds the contract and the examples. Nothing runs yet: the macros, the router and the server are still to be written.

## The contract

1. A route is a file under `src/routes`. The path of the file is the URL, as in the Python port.
2. A route is a `.rs` file with a `#[page]` function. Its parameters are the route parameters, typed by the function.
3. A `layout.rs` in a folder wraps the pages below it with `#[layout]`. It receives the page as `children` and the page metadata.
4. An island is a `#[component]` compiled with the application, or a React, Preact, Vue, Svelte or Solid component served by the islands runtime. Both carry `client:load`, `client:idle`, `client:visible` or `client:only`.
5. The build emits the same `__nexy__/` layout and the same `nexyconfig` behaviour as the Python port.

The template is a `view!` block. Rust has no JSX in the language, so `view!` is a macro: the HTML is parsed by the Rust tokenizer, an unknown attribute or an unclosed tag fails the build, and every `{ expression }` is type-checked.

## A page

`src/routes/posts/[slug].rs`

```rust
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
```

The file name `[slug].rs` gives the `slug: String` parameter. A mismatch between the file name and the function signature fails the build.

## A layout

`src/routes/posts/layout.rs`

```rust
use nexy::prelude::*;

#[layout]
pub fn layout(children: View, metadata: Metadata) -> View {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="UTF-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1.0" />
                {metadata.html()}
                <Vite />
            </head>
            <body>
                <SiteNav client:load />
                <main>{children}</main>
            </body>
        </html>
    }
}
```

## An island

`src/components/comments.rs`

```rust
use nexy::prelude::*;

#[component]
pub fn Comments(post_id: u64) -> View {
    view! {
        <p class="text-sm" data-post={post_id.to_string()}>
            "Comments load in the browser."
        </p>
    }
}
```

An island written in React, Vue or Svelte stays a `.tsx`, `.vue` or `.svelte` file and is mounted by the islands runtime. The Rust component is for an island that does not need a JavaScript framework.

## Relationship to nexy-server and nexy-compiler

`nexy-server` and `nexy-compiler` make the Python port faster: they replace uvicorn, Starlette, FastAPI and Vite, and the application stays Python. This repository is a different thing, a port where the application is written in Rust.

What it reuses:

- `nexy-compiler` for the client build and the `.nexy` assets of a project.
- `nexy-server` for the HTTP core once that core stands alone.
- The islands runtime for the JavaScript frameworks, run in an embedded engine.

## Roadmap

1. The crate skeleton, the `view!` macro and the route table generated at build time.
2. The server on Axum and Tokio, with the same router rules as the Python port.
3. Server rendering, metadata and `revalidate`.
4. Islands, native first, then the JavaScript frameworks through the embedded engine.
5. A conformance suite shared with the other ports, comparing the HTML each one renders.

## The other ports

- `nexy`: Python, the reference.
- `nexy.ts`: TypeScript and JavaScript, with a JSX template.
- `nexy.yk`: Yidika, with an HTML template.

## License

MIT
