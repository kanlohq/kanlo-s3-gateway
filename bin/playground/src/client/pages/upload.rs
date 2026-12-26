//! File upload component for the S3 Playground.

use js_sys::Uint8Array;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Event, File, HtmlInputElement};

use crate::server::upload_file::upload_file;

/// File upload component for the S3 Playground.
#[component]
#[expect(
    unreachable_pub,
    reason = "This component is only used within this crate"
)]
pub(crate) fn Upload() -> impl IntoView {
    let (filename, set_filename) = signal(None::<String>);
    let (selected_file, set_selected_file) = signal(None::<File>);
    let (object_key, set_object_key) = signal(String::new());
    let (uploading, set_uploading) = signal(false);
    let (status, set_status) = signal(None::<String>);

    let on_file_change = move |event: Event| {
        let input = event
            .target()
            .and_then(|target| target.dyn_into::<HtmlInputElement>().ok());

        if let Some(file) = input
            .and_then(|input| input.files())
            .and_then(|files| files.get(0))
        {
            let name = file.name();

            set_object_key.set(name.clone());
            set_filename.set(Some(name));
            set_selected_file.set(Some(file));
            set_status.set(None);
        }
    };

    let on_upload = move |_| {
        let Some(file) = selected_file.get() else {
            return;
        };

        let key = object_key.get();

        set_uploading.set(true);
        set_status.set(None);

        spawn_local(async move {
            let result = async {
                let buffer = JsFuture::from(file.array_buffer())
                    .await
                    .map_err(|error: JsValue| format!("File read failed: {error:?}"))?;

                let data = Uint8Array::new(&buffer).to_vec();

                upload_file(key, data)
                    .await
                    .map_err(|error| error.to_string())
            }
            .await;

            set_uploading.set(false);

            set_status.set(Some(match result {
                Ok(()) => "Upload successful".to_string(),
                Err(error) => format!("Upload failed: {error}"),
            }));
        });
    };

    view! {
        <section class="space-y-5 rounded-xl border p-6">
            <h2 class="text-lg font-semibold">"Upload file"</h2>

            <div class="space-y-2">
                <label for="file" class="block text-sm font-medium">
                    "File"
                </label>
                <input
                    id="file"
                    type="file"
                    on:change=on_file_change
                    class="block w-full text-sm"
                />
            </div>

            <div class="space-y-2">
                <label for="object-key" class="block text-sm font-medium">
                    "Object Key"
                </label>
                <input
                    id="object-key"
                    type="text"
                    class="w-full rounded-lg border bg-background px-3 py-2"
                    prop:value=move || object_key.get()
                    on:input=move |event| {
                        set_object_key.set(event_target_value(&event));
                    }
                />
            </div>

            <Show when=move || filename.get().is_some()>
                <p class="text-sm text-muted-foreground">
                    "Selected: "
                    {move || filename.get().unwrap_or_default()}
                </p>
            </Show>

            <button
                type="button"
                disabled=move || selected_file.get().is_none()
                    || uploading.get()
                    || object_key.get().trim().is_empty()
                on:click=on_upload
                class="w-full rounded-lg bg-primary px-4 py-2 font-medium text-primary-foreground disabled:opacity-50"
            >
                {move || if uploading.get() { "Uploading..." } else { "Upload" }}
            </button>

            <Show when=move || status.get().is_some()>
                <p class="text-sm">
                    {move || status.get().unwrap_or_default()}
                </p>
            </Show>
        </section>
    }
}
