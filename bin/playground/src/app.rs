use leptos::prelude::*;
use leptos_meta::{Title, provide_meta_context};
use crate::client::pages::upload::Upload;

/// The main application component.
#[component]
#[expect(
    unreachable_pub,
    reason = "This component is only used within this crate"
)]
pub(crate) fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Title text="Kanlo S3 Playground" />
        <main>
            <h1>"Kanlo S3 Playground"</h1>

            <Upload />
        </main>
    }
}
