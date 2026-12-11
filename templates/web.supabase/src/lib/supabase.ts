import { createClient } from "@supabase/supabase-js";
import type { Database } from "./database.types";

/** The Supabase client, typed by the schema `just db-types` generates. */
export const supabase = createClient<Database>(
  import.meta.env.VITE_SUPABASE_URL,
  import.meta.env.VITE_SUPABASE_PUBLISHABLE_KEY,
);
