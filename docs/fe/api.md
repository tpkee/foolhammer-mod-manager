# Frontend API layer

```
src/
  api/
    generated/            # generator output; never edited by hand, not auto-imported
    keys.ts               # query key factory
    unwrap.ts             # command error result → thrown error
    <resource>.ts         # models, mappers, queries, mutations of one resource, in that order
  plugins/
    query.ts              # QueryClient and its defaults
    backend-events.ts     # backend events → cache updates
```

## Models

- A model is the type components, composables and stores work with. Only `api/` imports from `generated/`.
- By default a model aliases the DTO: `export type Item = ItemResponseDto`.
- A model gets its own interface only when the UI needs a different shape: normalized `null`s, parsed values, sorted lists, tuples turned into objects.
- Nested DTOs follow the same rule. A nested model with its own shape gets its own mapper, called by the parent's mapper.

## Mappers

- `to<Model>(dto)` maps a response DTO to its model. It exists for every model that is not an alias.
- `to<Name>Request(input)` maps UI input to a request DTO. It exists only when the input shape differs from the request.
- Mappers are pure: no reactivity, no I/O.
- Responses are mapped inside the query function and before `setQueryData`. The cache only holds models.

## Queries

- For reads without side effects.
- Named `use<Model>()` for one item and `use<Model>s()` for a list.
- Ids are taken as `MaybeRefOrGetter`. The query is `enabled` only when every id is set.
- The key comes from `queryKeys`. The function calls the command, unwraps the result and maps it.

```ts
export function useChild(parentId: MaybeRefOrGetter<Nullable<string>>, childId: MaybeRefOrGetter<Nullable<string>>) {
  return useQuery({
    queryKey: computed(() => queryKeys.parent.child(toValue(parentId)!, toValue(childId)!)),
    queryFn: async () => toChild(unwrap(await commands.getChild(toValue(childId)!))),
    enabled: () => !!toValue(parentId) && !!toValue(childId),
  })
}
```

## Mutations

- For commands that change state or have side effects: writes, exports, process launches.
- Named `use<Verb><Model>()`, returning `useMutation`.
- `onSuccess` updates the cache:
  - the entity the command returns: map it and `setQueryData`;
  - everything else the command changed: `invalidateQueries` on the narrowest key that covers it;
  - nothing cached changed: no cache update.
- No toasts, navigation or other UI in `api/`. The caller handles success and errors.

```ts
export function useRenameChild() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async (input: { parentId: string, childId: string, name: string }) =>
      toChild(unwrap(await commands.renameChild(input.childId, input.name))),
    onSuccess: (child, { parentId }) => {
      queryClient.setQueryData(queryKeys.parent.child(parentId, child.id), child)
      return queryClient.invalidateQueries({
        queryKey: queryKeys.parent.detail(parentId)
      })
    },
  })
}
```

## Query keys

- Every key is built in `keys.ts`. Key arrays are never written inline.
- Keys are hierarchical: a child key spreads its parent. Invalidating a key invalidates all its children.
- Data scoped to a parent entity starts with the parent's `all` key, so invalidating it refreshes everything under that parent.
- A command with side effects that must not rerun on invalidation gets a key outside the prefix it would otherwise belong to.

```ts
export const queryKeys = {
  settings: () => ['settings'] as const,
  parent: {
    all: (parentId: string) => ['parent', parentId] as const,
    detail: (parentId: string) => [
      ...queryKeys.parent.all(parentId),
      'detail'
    ] as const,
    children: (parentId: string) => [
      ...queryKeys.parent.all(parentId),
      'children'
    ] as const,
    child: (parentId: string, childId: string) => [
      ...queryKeys.parent.children(parentId),
      childId
    ] as const,
  },
}
```

## Backend events

- `plugins/backend-events.ts` is the only place that listens to backend events.
- Each handler maps the payload and calls `invalidateQueries` or `setQueryData`.
- State an event carries gets a query of its own, seeded by a command and updated from the event.

## Query client

`plugins/query.ts` sets `staleTime: Infinity`, `refetchOnWindowFocus: false` and `retry: false`. Data changes only through mutations and backend events.
