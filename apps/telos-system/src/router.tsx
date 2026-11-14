import { HeadContent, createRootRoute, createRouter } from "@tanstack/react-router";
import { z } from "zod";
import App from "./app";

const rootSearchSchema = z.object({ view: z.string().optional() }).passthrough();

function RootRouteView() {
  return (
    <>
      <HeadContent />
      <App />
    </>
  );
}

const rootRoute = createRootRoute({
  validateSearch: rootSearchSchema,
  head: () => ({
    meta: [
      { title: "Telos System" },
      {
        name: "description",
        content: "Browse Telos packages and explore live system sessions.",
      },
    ],
  }),
  component: RootRouteView,
});

export function getRouter() {
  return createRouter({
    routeTree: rootRoute,
    scrollRestoration: true,
    defaultPreload: "intent",
  });
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof getRouter>;
  }
}
