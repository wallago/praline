-- Notes: anyone may read them, only their author may write them.
create table public.notes (
  id bigint generated always as identity primary key,
  body text not null check (char_length(body) between 1 and 1000),
  author uuid references auth.users on delete set null default auth.uid(),
  created_at timestamptz not null default now()
);

alter table public.notes enable row level security;

create policy "notes are public"
  on public.notes for select
  to anon, authenticated
  using (true);

create policy "authors add their own notes"
  on public.notes for insert
  to authenticated
  with check ((select auth.uid()) = author);

-- The Data API only sees what is granted; the policies above then filter rows.
grant select on public.notes to anon, authenticated;
grant insert (body) on public.notes to authenticated;
-- A server holding the secret key acts as service_role, which skips the
-- policies but still needs the grant.
grant select, insert, update, delete on public.notes to service_role;
