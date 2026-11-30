import { RouterProvider, createHashHistory, createRouter } from "@tanstack/react-router";
import { ThemeProvider } from "next-themes";
import { I18nextProvider } from "react-i18next";

import { i18n } from "@/lib/i18n";
import { routeTree } from "@/routeTree.gen";

const router = createRouter({ routeTree, history: createHashHistory() });

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}

export default function App() {
  return (
    <I18nextProvider i18n={i18n}>
      <ThemeProvider attribute="class" defaultTheme="system" enableSystem disableTransitionOnChange>
        <RouterProvider router={router} />
      </ThemeProvider>
    </I18nextProvider>
  );
}
