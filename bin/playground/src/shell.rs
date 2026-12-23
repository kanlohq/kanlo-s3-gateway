use leptos::config::LeptosOptions;
use leptos::prelude::*;
use leptos_meta::{Link, Meta, MetaTags, Script, Stylesheet, Title, provide_meta_context};

use crate::app::App;

const THEME_INIT_SCRIPT: &str = r#"(function(){try{
  var stored = localStorage.getItem("mode-watcher-mode");
  var system = window.matchMedia("(prefers-color-scheme: dark)").matches;
  var dark = stored === "dark" || ((!stored || stored === "system") && system);
  var root = document.documentElement;
  root.classList.toggle("dark", dark);
  root.style.colorScheme = dark ? "dark" : "light";
}catch(_){}})();"#;

pub(crate) fn shell(options: LeptosOptions) -> impl IntoView {
    provide_meta_context();

    view! {
        <html lang="en">
            <head>
                <Title text="Kanlo S3 Playground" />
                <Meta charset="utf-8" />
                <Meta name="viewport" content="width=device-width, initial-scale=1" />
                <Meta name="text-scale" content="scale" />
                <Meta name="color-scheme" content="light dark" />
                <Script type_="text/javascript">{THEME_INIT_SCRIPT}</Script>
                <Stylesheet id="kanlo-css" href="/pkg/kanlo.css" />
                <Link rel="icon" type_="image/png" href="/icons/favicon-96x96.png?v=20260810" sizes="96x96" />
                <Link rel="icon" type_="image/svg+xml" href="/icons/favicon.svg?v=20260810" />
                <Link rel="shortcut icon" href="/icons/favicon.ico?v=20260810" />
                <Link rel="apple-touch-icon" href="/icons/apple-touch-icon.png?v=20260810" />
                <Meta name="apple-mobile-web-app-title" content="Kanlo" />
                <Link rel="manifest" href="/icons/site.webmanifest?v=20260810" />
                <HydrationScripts options=options />
                <MetaTags />
            </head>
            <body class="min-h-dvh flex flex-col">
                <App />
            </body>
        </html>
    }
}
