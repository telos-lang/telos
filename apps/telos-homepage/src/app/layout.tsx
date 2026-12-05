import type {Metadata} from "next";import "./globals.css";import {Header} from "@/components/header";import {GlobalSearchProvider} from "@/components/search/global-search-provider";
export const metadata:Metadata={title:{default:"Telos — The language book",template:"%s · Telos"},description:"A language book, developer patterns, Universe reference, and semantic atlas."};
export default function RootLayout({children}:{children:React.ReactNode}){return <html lang="en" className="dark" suppressHydrationWarning><body><GlobalSearchProvider><Header/>{children}</GlobalSearchProvider></body></html>}
