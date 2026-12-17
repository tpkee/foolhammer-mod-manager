# Frontend API layer

```
src/
  api/
    generated/            # generator output; never edited by hand, not auto-imported
    <resource>.ts         # queries, mutations and query keys of one resource, in that order
  types/
    <resource>.ts         # models of one resource
  utils/
    mappers/
      <resource>.ts       # DTO ↔ model mappers of one resource
  plugins/
    query.ts              # QueryClient, its defaults, mutation invalidation and backend events
```

## Commands

- The generated `commands` resolve to the response DTO. A failed command rejects with the backend's `{ code, message }`.
- Commands are called as they are: no wrapper, no `try`/`catch` in `api/`.

## Models

- A model is the type components, composables and stores work with. Models live in `types/<resource>.ts`.
- Only `api/`, `types/` and `utils/mappers/` import from `generated/`. `types/` and `utils/mappers/` use `import type` only.
- By default a model aliases the DTO: `export type Item = ItemResponseDto`.
- A model gets its own interface only when the UI needs a different shape: normalized `null`s, parsed values, sorted lists, tuples turned into objects.
- Nested DTOs follow the same rule. A nested model with its own shape gets its own mapper, called by the parent's mapper.

## Mappers

- `to<Model>(dto)` maps a response DTO to its model. It exists for every model that is not an alias.
- `to<Model>s(dtos)` maps a list response. It exists for every list of a mapped model, so `select` gets a stable function.
- `to<Name>Request(input)` maps UI input to a request DTO. It exists only when the input shape differs from the request.
- Mappers live in `utils/mappers/<resource>.ts` and are imported explicitly, only by `api/` and `plugins/query.ts`.
- Mappers are pure: no reactivity, no I/O.
- The cache holds response DTOs. Queries map them in `select`, so `setQueryData` stores the DTO as the command returned it.

## Queries

- For reads without side effects.
- Named `use<Model>()` for one item and `use<Model>s()` for a list.
- Ids are taken as `MaybeRefOrGetter`. An id that is always set (the selected game) is a plain `string`; an optional id is `Nullable<string>`, and the query is `enabled` only when it is set.
- The function calls the command and returns its response. `select` maps it with a mapper defined at module level, never an inline function.

```ts
export function useChildren(parentId: MaybeRefOrGetter<string>) {
  return useQuery({
    queryKey: computed(() => childKeys.list(toValue(parentId))),
    queryFn: () => commands.getChildren(toValue(parentId)),
    select: toChildren,
  })
}

export function useChild(parentId: MaybeRefOrGetter<string>, childId: MaybeRefOrGetter<Nullable<string>>) {
  return useQuery({
    queryKey: computed(() => childKeys.detail(toValue(parentId), toValue(childId)!)),
    queryFn: () => commands.getChild(toValue(childId)!),
    select: toChild,
    enabled: () => !!toValue(childId),
  })
}
```

## Mutations

- For commands that change state or have side effects: writes, exports, process launches.
- Named `use<Verb><Model>()`, returning `useMutation`.
- What the command changed in the cache:
  - the entity the command returns: `setQueryData` in `onSuccess`, with the response as is;
  - everything else: `meta.invalidates`, the narrowest keys that cover it. Either a `QueryKey[]` or `(variables, data) => QueryKey[]`. The query client invalidates them after the mutation succeeds, and the mutation waits for them;
  - nothing cached changed: neither.
- No toasts, navigation or other UI in `api/`. The caller handles success and errors.

```ts
export function useRenameChild() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (input: { parentId: string, childId: string, name: string }) =>
      commands.renameChild(input.childId, input.name),
    onSuccess: (child, { parentId }) => {
      queryClient.setQueryData(childKeys.detail(parentId, child.id), child)
    },
    meta: {
      invalidates: ({ parentId }) => [
        parentKeys.detail(parentId)
      ],
    },
  })
}
```

## Query keys

- Each resource builds its keys in `<resource>Keys`, at the bottom of its `api/<resource>.ts`. Key arrays are never written inline.
- Keys are hierarchical: a child key spreads its parent. Invalidating a key invalidates all its children.
- Data scoped to a parent entity starts with the parent's `all` key, so invalidating it refreshes everything under that parent.
- A command with side effects that must not rerun on invalidation gets a key outside the prefix it would otherwise belong to.

```ts
// api/parents.ts
export const parentKeys = {
  all: (parentId: string) => ['parent', parentId] as const,
  detail: (parentId: string) => [
    ...parentKeys.all(parentId),
    'detail',
  ] as const,
}

// api/children.ts
export const childKeys = {
  list: (parentId: string) => [
    ...parentKeys.all(parentId),
    'children',
  ] as const,
  detail: (parentId: string, childId: string) => [
    ...childKeys.list(parentId),
    childId,
  ] as const,
}
```

## Backend events

- Some backend changes come from no mutation: the file watcher sees a pack added or removed, the game process starts or stops.
- `plugins/query.ts` is the only place that listens to backend events, for as long as the app runs.
- Each handler invalidates the keys the event covers, or calls `setQueryData` with the payload.
- State an event carries gets a query of its own, seeded by a command and updated from the event.

## Query client

`plugins/query.ts` sets `staleTime: Infinity`, `refetchOnWindowFocus: false` and `retry: false`. Data changes only through mutations and backend events.
