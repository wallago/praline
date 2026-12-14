import { render, screen } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";
import { Notes } from "./Notes";

/** What the mocked query answers next. */
const answer = vi.hoisted(() => ({
  current: { data: null, error: null } as { data: unknown; error: { message: string } | null },
}));

vi.mock("../lib/supabase", () => ({
  supabase: {
    from: () => ({
      select: () => ({ order: () => Promise.resolve(answer.current) }),
    }),
  },
}));

beforeEach(() => {
  answer.current = { data: [], error: null };
});

test("lists the notes it reads", async () => {
  answer.current = { data: [{ id: 1, body: "first" }], error: null };
  render(<Notes />);
  expect((await screen.findByRole("listitem")).textContent).toBe("first");
});

test("says when there are none", async () => {
  render(<Notes />);
  expect(await screen.findByText("No notes yet.")).toBeTruthy();
});

test("shows the error when the query fails", async () => {
  answer.current = { data: null, error: { message: "offline" } };
  render(<Notes />);
  expect((await screen.findByRole("alert")).textContent).toContain("offline");
});
