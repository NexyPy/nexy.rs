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
