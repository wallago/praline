import { describe, expect, test } from "vitest";
import { supabase } from "./supabase";

// Talks to the local stack, so only `just db-test` turns it on.
describe.skipIf(!import.meta.env.SUPABASE_DB_TEST)("against the local stack", () => {
  test("anyone reads the notes", async () => {
    const { data, error } = await supabase.from("notes").select("id, body");
    expect(error).toBeNull();
    expect(Array.isArray(data)).toBe(true);
  });

  test("an anonymous visitor cannot add a note", async () => {
    const { error } = await supabase.from("notes").insert({ body: "nope" });
    expect(error?.code).toBe("42501");
  });
});
