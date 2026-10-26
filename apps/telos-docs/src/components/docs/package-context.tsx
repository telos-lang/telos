import { useRouterState } from "@tanstack/react-router";
import { createContext, useContext } from "react";
import { defaultView, packageView, type PackageView } from "~/lib/bundle";

const PackageContext = createContext<PackageView>(defaultView);

function viewForPath(pathname: string): PackageView {
  const match = /^\/packages\/([^/]+)\/([^/]+)(?:\/|$)/.exec(pathname);
  if (!match || !match[1] || !match[2]) return defaultView;
  try {
    return packageView(decodeURIComponent(match[1]), decodeURIComponent(match[2])) ?? defaultView;
  } catch {
    return defaultView;
  }
}

/** Provides the package selected by a package/version route to shared navigation components. */
export function PackageProvider({ children }: { children: React.ReactNode }) {
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  return <PackageContext.Provider value={viewForPath(pathname)}>{children}</PackageContext.Provider>;
}

export function usePackageView() {
  return useContext(PackageContext);
}
