# Frontend docs

Guidelines for the frontend of Foolhammer Mod Manager: a Nuxt app running inside a Tauri window. The Rust backend in `src-tauri/` owns the data, the database and the file system. The frontend calls its commands, listens to its events and renders the result.

## Stack

- Nuxt 4, client-only (`ssr: false`), source in `app/`
- Vue 3 and TypeScript
- TanStack Vue Query for backend data, Pinia for client state
- Tauri v2 commands and events, with TypeScript types generated from the Rust DTOs
- Tailwind CSS 4 and Reka UI for styling and primitives
- TanStack Vue Table for tables
- `@nuxtjs/i18n` for translations, VueUse for utilities

## Table of contents

### Frontend

- [Frontend structure](structure.md)
- [Frontend API layer](api.md)
