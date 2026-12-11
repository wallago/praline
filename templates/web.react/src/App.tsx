import { Counter } from "./components/Counter";
// {if:web.supabase}
import { Notes } from "./components/Notes";
// {endif:web.supabase}

/** The page: a heading and its components. */
export function App() {
  return (
    <main>
      <h1>{name}</h1>
      <Counter />
      {/* {if:web.supabase} */}
      <Notes />
      {/* {endif:web.supabase} */}
    </main>
  );
}
