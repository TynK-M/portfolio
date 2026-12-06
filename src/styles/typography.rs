pub fn import_font() -> String {
    format!(
        r#"
        @font-face {{
            font-family: 'Ubuntu Mono';
            src: url('{regular}') format('woff2');
            font-weight: 400;
            font-style: normal;
            font-display: swap;
        }}

        @font-face {{
            font-family: 'Ubuntu Mono';
            src: url('{bold}') format('woff2');
            font-weight: 700;
            font-style: normal;
            font-display: swap;
        }}
        "#,
        regular = crate::config::url("fonts/ubuntu-mono-regular.woff2"),
        bold = crate::config::url("fonts/ubuntu-mono-bold.woff2"),
    )
}

pub fn stylesheet() -> String {
    r#"
        body {
            font-family: var(--font-family);
            line-height: var(--line-height-base);
        }

        h1, h2, p {
            margin-top: 0;
        }

        h1 {
            font-size: var(--font-size-hero);
            line-height: var(--line-height-heading);
            letter-spacing: -0.04em;
            font-weight: var(--font-weight-bold);
        }

        h2 {
            font-size: var(--font-size-large);
            font-weight: 500;
            letter-spacing: -0.02em;
        }

        p {
            font-size: var(--font-size-base);
        }

        a {
            text-decoration: none;
        }
    "#
    .to_string()
}
