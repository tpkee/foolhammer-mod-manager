# Frontend structure

The frontend project structure with its guidelines and conventions.

## Layout

```
app/
  app.vue
  layouts/                # app shell wrapping the pages
  pages/                  # one file per route; composes components
  plugins/
    query.ts              # QueryClient and its defaults
    backend-events.ts     # backend events → cache updates
  api/                    # the only layer that talks to the backend
    generated/            # generator output; never edited by hand
    keys.ts               # query key factory
    unwrap.ts             # command error result → thrown error
    <resource>.ts         # models, mappers, queries and mutations of one resource
  components/
    ui/                   # design-system primitives, no domain knowledge
    layout/               # parts of the app shell
    <area>/               # components of one area of the UI
  composables/            # shared stateful logic
    <area>/               # stateful logic of one area
  stores/                 # client state shared across routes
  utils/                  # pure functions, no reactivity, no I/O
  types/                  # global ambient type helpers
  assets/                 # CSS, fonts and images processed by Vite
i18n/locales/             # one JSON file per locale
public/                   # files served unchanged
```

- A **resource** is a backend entity with its own commands. Each gets one file in `api/`.
- An **area** is a part of the UI: a screen or a feature spanning screens. Each gets a folder in `components/` and, when needed, in `composables/`. An area may use several resources. A component goes in the area of the screen that shows it.

## Rules

1. Only `api/` calls backend commands. Only `plugins/backend-events.ts` listens to backend events.
2. Backend data lives in the query cache. It is never copied into a store or a shared ref.
3. Stores hold client state that more than one route needs. State shared within one route stays in the page: props down, events up, `provide`/`inject` past two levels.
4. Code used by one area lives in that area's folder. It moves to the shared level when a second area needs it.
5. Imports follow the matrix below. `types/` may be used everywhere.

| Row imports column → | `components` | `ui` | `composables` | `stores` | `api` | `generated` | `utils` |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| `pages`, `layouts` | ✓ | ✓ | ✓ | ✓ | ✓ | · | ✓ |
| `components` | ✓ | ✓ | ✓ | ✓ | ✓ | · | ✓ |
| `ui` | · | ✓ | · | · | · | · | ✓ |
| `composables` | · | · | ✓ | ✓ | ✓ | · | ✓ |
| `stores` | · | · | ✓ | ✓ | ✓ | · | ✓ |
| `plugins` | · | · | · | ✓ | ✓ | · | ✓ |
| `api` | · | · | · | · | ✓ | ✓ | ✓ |
| `utils` | · | · | · | · | · | · | ✓ |

`ui` is `components/ui/`; `components` is every other folder in `components/`. `generated` is `api/generated/`.

## Where does it go

| What | Where |
|---|---|
| A route | `pages/<route>.vue` |
| A backend read | Query in `api/<resource>.ts` |
| A backend command that changes state or has side effects | Mutation in `api/<resource>.ts` |
| A domain type | Model in `api/<resource>.ts` |
| A DTO the UI needs in another shape | Model and `to<Model>` mapper in `api/<resource>.ts` |
| A reaction to a backend event | `plugins/backend-events.ts` |
| A query key | `api/keys.ts` |
| A dialog | `components/<area>/Dialog<Name>.vue`, built on the modal primitive |
| A button, input, modal or other primitive | `components/ui/App<Name>.vue` |
| A component shared by several areas | `components/<Name>.vue` |
| Stateful logic reused within one area | `composables/<area>/use<Name>.ts` |
| Stateful logic reused across areas | `composables/use<Name>.ts` |
| Client state shared across routes | `stores/<name>.ts` |
| A pure helper | `utils/<topic>.ts` |
| A type used by one module | That module |
| A global type helper | `types/<Name>.d.ts` |
| A translation | `i18n/locales/<locale>.json` |

## Conventions

### Components

- Registered without a path prefix: file names are unique across all of `components/`.
- `ui/` components are named `App<Name>` and take data through props as plain values.
- Outside `ui/`, a role prefix where one applies: `Dialog*`, `Table*`, `Item*`.

### Composables

- One exported composable per file, named `use<Name>.ts`.
- No module-level state. Shared state goes in a store.
- Composables and `api/` share the auto-import namespace: a composable never reuses a query or mutation name.

### Stores

- Pinia setup stores, file `stores/<name>.ts`, exported as `use<Name>Store`.
- Valid content: selections, unsaved edits and their undo history, UI progress that outlives a route.
- A store may hold an edit buffer on top of a cached entity, never the entity itself.
- Loading and error flags of backend reads stay on the query.

### Translations

A top-level key is either a component name in camelCase or a shared group: `dialogs`, `toasts`, `validation`.
