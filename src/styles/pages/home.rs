pub fn stylesheet() -> String {
    r#"
        .hero {
            display: flex;
            flex-direction: column;
            gap: var(--space-4);
            margin-bottom: var(--space-8);
            padding: var(--space-2) 0;
        }

        .hero h1 {
            max-width: var(--content-width);
            margin: 0 0 var(--space-2);
            font-size: clamp(2.5rem, 6vw, 4rem);
            line-height: 1.1;
        }

        .hero p {
            max-width: var(--text-width);
            font-size: var(--font-size-large);
            line-height: 1.7;
        }

        .hero-actions {
            display: flex;
            flex-wrap: wrap;
            gap: var(--space-8);
            margin-top: var(--space-2);
        }

        section:not(.hero) {
            margin-bottom: var(--space-16);
        }

        section:not(.hero) h2 {
            margin-bottom: var(--space-6);
        }

        .intro p,
        .contact-cta p {
            max-width: 680px;
            line-height: 1.7;
        }

        .text-link {
            display: inline-flex;
            align-items: center;
            gap: var(--space-2);
            margin-top: var(--space-3);
            color: var(--color-foreground);
            text-decoration: none;
            transition: color 150ms ease, transform 150ms ease;
        }

        .text-link:hover {
            color: var(--color-aqua);
            transform: translateX(4px);
        }

        .interest-grid {
            display: grid;
            grid-template-columns: repeat(3, minmax(0, 1fr));
            gap: var(--space-5);
            margin-top: var(--space-5);
        }

        .interest {
            padding: var(--space-4);
            border: 1px solid var(--color-border);
            border-radius: var(--radius-md);
        }

        .interest h3 {
            margin-top: 0;
        }

        .interest p {
            margin-bottom: 0;
            line-height: 1.6;
            color: var(--color-muted);
        }

        .contact-cta {
            padding: var(--space-6);
            border: 1px solid var(--color-border);
            border-radius: var(--radius-md);
        }

        .contact-cta .button {
            display: inline-flex;
            align-items: center;
            justify-content: center;
            margin-top: var(--space-3);
        }

        @media (max-width: 640px) {
            .hero {
                padding: var(--space-6) 0;
            }

            .interest-grid {
                grid-template-columns: 1fr;
                gap: var(--space-3);
            }

            .contact-cta {
                padding: var(--space-4);
            }

            .hero-actions {
                flex-direction: column;
                align-items: flex-start;
                gap: var(--space-3);
            }
        }
    "#
    .to_string()
}
