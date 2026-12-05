"use client";
import Link from "next/link";
import {usePathname} from "next/navigation";
import {Search,Sun,Moon,BookOpen,Network,LibraryBig,Code2} from "lucide-react";
import {TelosMark} from "./brand";
import {Button} from "./ui/button";
import {useGlobalSearch} from "./search/global-search-provider";
export function Header(){
 const path=usePathname(),{openSearch,light,setTheme}=useGlobalSearch();
 const links=[{href:"/book",label:"Book",Icon:BookOpen},{href:"/reference",label:"Reference",Icon:LibraryBig},{href:"/atlas",label:"Atlas",Icon:Network},{href:"/source",label:"Source",Icon:Code2}];
 return <header className="topbar"><Link href="/" className="wordmark"><TelosMark className="brand-mark"/><span>telos</span></Link><nav aria-label="Main navigation">{links.map(({href,label,Icon})=><Link key={href} href={href} className={path.startsWith(href)?"active":""}><Icon size={16} strokeWidth={1.7}/>{label}</Link>)}</nav><div className="header-actions"><Button variant="outline" className="search-trigger" aria-label="Search Telos" aria-haspopup="dialog" onClick={()=>openSearch()}><Search/><span>Search Telos</span><kbd>⌘ / Ctrl K</kbd></Button><Button size="icon" variant="ghost" aria-label="Toggle color theme" onClick={()=>setTheme(!light)}>{light?<Moon/>:<Sun/>}</Button></div></header>;
}
