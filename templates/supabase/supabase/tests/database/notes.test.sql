-- Run by `supabase test db` (`just db-test`), each file in a rolled-back
-- transaction, so it leaves the database as it found it.
begin;
select plan(6);

select has_table('public', 'notes', 'notes exists');
select is(
  (select relrowsecurity from pg_class where oid = 'public.notes'::regclass),
  true,
  'notes has row level security on'
);

insert into public.notes (body) values ('written by the test');

set local role anon;
select ok(
  exists (select from public.notes where body = 'written by the test'),
  'anyone reads the notes'
);
select throws_ok(
  $$ insert into public.notes (body) values ('nope') $$,
  '42501',
  null,
  'an anonymous visitor cannot add a note'
);

reset role;
set local role authenticated;
select throws_ok(
  $$ insert into public.notes (body) values ('signed out') $$,
  '42501',
  null,
  'a note needs its author signed in'
);

reset role;
set local role service_role;
select ok(
  exists (select from public.notes where body = 'written by the test'),
  'a server holding the secret key reads the notes'
);

select * from finish();
rollback;
