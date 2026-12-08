# Domain docs

How engineering skills consume this repo's domain docs when exploring.

## Before exploring, read these

- **`CONTEXT.md`** at the repo root, or
- **`CONTEXT-MAP.md`** at the repo root if it exists. It points at one `CONTEXT.md` per context. Read each relevant to the topic.
- **`docs/adr/`**: ADRs that touch the area you are about to work in.

If any of these files do not exist, proceed silently. Do not flag the absence or create a file to fill it. `/grill-with-docs` creates them when a term or decision needs a home.

This repo is one context: a Windows desktop app. User docs: `docs/GETTING_STARTED.md`, `docs/CONFIGURATION.md`. Store packaging: `docs/store/README.md`. The GPUI spike decision is `docs/spike-gpui.md`.

## Public vs local

Tickets, task lists, and in-flight architecture spikes never live under `docs/`. Local tickets: `.scratch/panopticon/issues/`. Operator architecture: `.scratch/architecture/`. `docs/adr/` is the published decision log only when a contributor doc treats it as public.

## Use the glossary's vocabulary

When output names a domain concept, use the `CONTEXT.md` term. Do not drift to synonyms the glossary avoids.

If the concept is missing from the glossary: inventing language the project does not use (reconsider), or a real gap (note it for `/grill-with-docs`).
