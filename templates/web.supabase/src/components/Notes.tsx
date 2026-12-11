import { useEffect, useState } from "react";
import type { Tables } from "../lib/database.types";
import { supabase } from "../lib/supabase";

/** What the list shows of a note. */
type Note = Pick<Tables<"notes">, "id" | "body">;

/** Lists the notes, oldest first, as row-level security lets anyone read them. */
export function Notes() {
  const [notes, setNotes] = useState<Note[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    void supabase
      .from("notes")
      .select("id, body")
      .order("created_at")
      .then(({ data, error }) => {
        if (!live) return;
        if (error) setError(error.message);
        else setNotes(data);
      });
    return () => {
      live = false;
    };
  }, []);

  if (error) return <p role="alert">Could not load the notes: {error}</p>;
  if (!notes) return <p>Loading notes…</p>;
  return (
    <section aria-label="Notes">
      <h2>Notes</h2>
      {notes.length === 0 ? (
        <p>No notes yet.</p>
      ) : (
        <ul>
          {notes.map((note) => (
            <li key={note.id}>{note.body}</li>
          ))}
        </ul>
      )}
    </section>
  );
}
