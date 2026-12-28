# {if:just}
# Where `db-types-check` writes the schema's types to compare them.
fresh_types := "node_modules/.cache/database.types.ts"

# Regenerate `src/lib/database.types.ts` from the local database's schema
[group('db')]
db-types: install
    supabase gen types typescript --local --schema public > src/lib/database.types.ts
    pnpm exec biome format --write src/lib/database.types.ts

# Fail if `src/lib/database.types.ts` no longer matches the local schema
[group('quality')]
db-types-check: install
    mkdir -p node_modules/.cache
    supabase gen types typescript --local --schema public > {{ fresh_types }}.raw
    pnpm exec biome format --stdin-file-path=src/lib/database.types.ts < {{ fresh_types }}.raw > {{ fresh_types }}
    diff -u src/lib/database.types.ts {{ fresh_types }}

# Run the tests that need the local Supabase stack, starting it if it's down
[group('quality')]
test-live: install
    supabase start
    supabase migration up --local
    @just db-types-check
    SUPABASE_DB_TEST=1 pnpm exec vitest run src/lib/supabase.db.test.ts
# {endif:just}
