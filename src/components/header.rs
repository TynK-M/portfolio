use maud::{Markup, html};

fn nav_link(label: &str, path: &str, current_page: &str, page: &str) -> Markup {
    html! {
        li {
            @if current_page == page {
                a href=(crate::config::url(path)) aria-current="page" {
                    (label)
                }
            } @else {
                a href=(crate::config::url(path)) {
                    (label)
                }
            }
        }
    }
}

fn navigation(current_page: &str) -> Markup {
    html! {
        nav aria-label="Main navigation" {
            ul {
                (nav_link("Home", "/", current_page, "home"))
                (nav_link("About", "about/", current_page, "about"))
                (nav_link("Projects", "projects/", current_page, "projects"))
                (nav_link("Contact", "contact/", current_page, "contact"))
            }
        }
    }
}

pub fn render(current_page: &str) -> Markup {
    html! {
        header class="site-header" {
            a class="site-logo" href=(crate::config::url("/")) {
                img
                    src=(crate::config::url("logo.webp"))
                    alt=""
                    width="32"
                    height="32";
                span { "Matteo Pauroso" }
            }

            div class="desktop-navigation" {
                (navigation(current_page))
            }

            details class="mobile-menu" {
                summary aria-label="Toggle navigation" {
                    img
                        src=(crate::config::url("/icons/menu.svg"))
                        alt=""
                        aria-hidden="true"
                        width="32"
                        height="32";
                }

                (navigation(current_page))
            }
        }
    }
}
