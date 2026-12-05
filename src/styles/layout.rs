use super::tokens;

pub fn import_icons() -> String {
    "@import url('https://fonts.googleapis.com/css2?family=Material+Symbols+Outlined');".to_string()
}

pub fn stylesheet() -> String {
    format!(
        r#"
        * {{
            box-sizing: border-box;
        }}

        body {{
            margin: 0;
        }}

        .site-header {{
            position: relative;
            width: min(var(--content-width), calc(100% - var(--space-12)));
            margin-inline: auto;
            padding-block: var(--space-6);

            display: flex;
            align-items: center;
            justify-content: space-between;
            gap: var(--space-4);
        }}

        .site-logo {{
            display: inline-flex;
            align-items: center;
            gap: var(--space-2);

            color: var(--color-foreground);
            font-weight: var(--font-weight-bold);
            text-decoration: none;
        }}

        .site-logo img {{
            display: block;
            width: var(--space-8);
            height: var(--space-8);
            object-fit: contain;
        }}

        .desktop-navigation {{
            display: block;
        }}

        .mobile-menu {{
            display: none;
        }}

        .site-header nav ul {{
            display: flex;
            align-items: center;
            gap: var(--space-6);
            list-style: none;
            margin: 0;
            padding: 0;
        }}

        .site-header nav a {{
            color: var(--color-muted);
            text-decoration: none;
            transition: color 150ms ease;
        }}

        .site-header nav a:hover,
        .site-header nav a[aria-current="page"] {{
            color: var(--color-aqua);
        }}

        .site-header nav a:focus-visible {{
            outline: 2px solid var(--color-aqua);
            outline-offset: 4px;
            border-radius: 2px;
        }}

        main {{
            width: min(var(--content-width), calc(100% - var(--space-12)));
            margin-inline: auto;
            padding-top: var(--hero-padding-top);
        }}

        .hero {{
            margin-bottom: var(--space-24);
        }}

        .hero h1 {{
            max-width: var(--content-width);
            margin-bottom: var(--space-6);
        }}

        .hero p {{
            max-width: var(--text-width);
            font-size: var(--font-size-large);
        }}

        section:not(.hero) {{
            margin-bottom: var(--space-16);
        }}

        section:not(.hero) h2 {{
            margin-bottom: var(--space-6);
        }}

        footer {{
            width: min(var(--content-width), calc(100% - var(--space-12)));
            margin: var(--space-24) auto 0;
            padding: var(--space-6) 0;
            border-top: 1px solid var(--color-border);
            text-align: center;
        }}

        footer p {{
            font-size: var(--font-size-small);
        }}

        @media (max-width: {}) {{
            .site-header {{
                flex-direction: row;
                align-items: center;
            }}

            .desktop-navigation {{
                display: none;
            }}

            .mobile-menu {{
                display: block;
                position: relative;
            }}

            .mobile-menu summary {{
                display: flex;
                align-items: center;
                justify-content: center;
                padding: 8px;
                cursor: pointer;
                list-style: none;
            }}

            .mobile-menu summary::-webkit-details-marker {{
                display: none;
            }}

            .mobile-menu summary::marker {{
                content: "";
            }}

            .mobile-menu .material-symbols-outlined {{
                font-size: 24px;
                line-height: 1;
                color: var(--color-foreground);
            }}

            .mobile-menu summary:focus-visible {{
                outline: 2px solid var(--color-aqua);
                outline-offset: 4px;
                border-radius: 2px;
            }}

            .mobile-menu nav {{
                position: absolute;
                top: calc(100% + var(--space-2));
                right: 0;
                z-index: 10;
                min-width: 180px;
                padding: var(--space-4);

                background: var(--color-background);
                border: 1px solid var(--color-border);
                border-radius: var(--space-2);
            }}

            .mobile-menu nav ul {{
                flex-direction: column;
                align-items: flex-start;
                gap: var(--space-4);
            }}

            main {{
                padding-top: var(--hero-padding-top-mobile);
            }}

            .hero {{
                margin-bottom: var(--space-16);
            }}
        }}
        "#,
        tokens::BREAKPOINT_MOBILE,
    )
}
