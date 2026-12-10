use crate::components::layout;
use maud::{Markup, html};

pub fn render() -> Markup {
    layout::render(
        "Matteo Pauroso",
        "Personal portfolio showcasing software development work, skills, and experience.",
        "",
        html! {
            section class="hero" {
                h1 { "Hello, I'm Matteo Pauroso." }
                p {
                    "I'm a software developer interested in building reliable, maintainable software and understanding how systems work under the hood."
                }

                div class="hero-actions" {
                    a class="button" href=(crate::config::url("/projects")) {
                        "Explore my projects"
                    }
                    a class="button button-secondary" href=(crate::config::url("/contact")) {
                        "Get in touch"
                    }
                }
            }

            section class="intro" {
                h2 { "A little about me" }
                p {
                    "I enjoy solving problems through software, exploring different "
                    "technologies, and understanding the principles behind the systems I build. "
                    "I'm particularly interested in backend development, software architecture, "
                    "and low-level programming."
                }

                a class="text-link" href=(crate::config::url("/about")) {
                    "More about me"
                    span aria-hidden="true" { " →" }
                }
            }

            section class="interests" {
                h2 { "What I enjoy" }

                div class="interest-grid" {
                    article class="interest" {
                        h3 { "Software engineering" }
                        p {
                            "Designing and building software that is reliable, "
                            "maintainable, and practical."
                        }
                    }

                    article class="interest" {
                        h3 { "Problem solving" }
                        p {
                            "Breaking down complex problems and finding "
                            "straightforward, effective solutions."
                        }
                    }

                    article class="interest" {
                        h3 { "Exploration" }
                        p {
                            "Experimenting with programming languages, tools, "
                            "and different approaches to software development."
                        }
                    }
                }
            }

            section class="contact-cta" {
                h2 { "Let's connect." }
                p {
                    "Have an interesting idea, a project in mind, "
                    "or simply want to talk? I'd be happy to hear from you."
                }

                a class="button" href=(crate::config::url("contact/")) {
                    "Get in touch"
                }
            }
        },
        &crate::styles::pages::home::stylesheet(),
    )
}
