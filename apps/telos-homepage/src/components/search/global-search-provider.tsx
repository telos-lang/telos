"use client";
import {createContext,useContext,useCallback,useEffect,useMemo,useRef,useState,type ReactNode} from "react";
import {usePathname,useRouter} from "next/navigation";
import {GlobalSearchDialog} from "./global-search-dialog";
import type {SearchAction,SearchMode} from "@/lib/search/model";
type Controller={openSearch:(mode?:SearchMode)=>void;registerAction:(action:SearchAction)=>()=>void;light:boolean;setTheme:(light:boolean)=>void};
const Context=createContext<Controller|null>(null);
export function useGlobalSearch(){const value=useContext(Context);if(!value)throw new Error("Missing global search provider");return value;}
export function useSearchAction(action:SearchAction|undefined){
 const {registerAction}=useGlobalSearch(),latest=useRef(action);latest.current=action;
 const id=action?.id,title=action?.title,description=action?.description,keywords=action?.keywords.join("\0");
 useEffect(()=>{if(!id||!title)return;return registerAction({id,title,description:description||"",keywords:keywords?.split("\0")||[],run:()=>latest.current?.run()});},[id,title,description,keywords,registerAction]);
}
export function GlobalSearchProvider({children}:{children:ReactNode}){
 const path=usePathname(),router=useRouter();
 const [mode,setMode]=useState<SearchMode|null>(null),[light,setLight]=useState(false),[actions,setActions]=useState<SearchAction[]>([]);
 const origin=useRef<HTMLElement|null>(null),opened=useRef(false);
 const setTheme=useCallback((value:boolean)=>{setLight(value);document.documentElement.classList.toggle("light",value);document.documentElement.classList.toggle("dark",!value);try{localStorage.setItem("telos-theme",value?"light":"dark")}catch{}},[]);
 useEffect(()=>{try{setTheme(localStorage.getItem("telos-theme")==="light")}catch{}},[setTheme]);
 const openSearch=useCallback((next:SearchMode="all")=>{if(!opened.current)origin.current=document.activeElement instanceof HTMLElement?document.activeElement:null;opened.current=true;setMode(next)},[]);
 const close=useCallback(()=>{opened.current=false;setMode(null)},[]);
 const restore=useCallback(()=>{if(origin.current?.isConnected)origin.current.focus({preventScroll:true});origin.current=null},[]);
 useEffect(()=>{close()},[path,close]);
 useEffect(()=>{
  const listener=(e:KeyboardEvent)=>{
   if(e.defaultPrevented||e.isComposing||e.repeat||!(e.ctrlKey||e.metaKey)||e.altKey)return;
   const key=e.key.toLowerCase();
   const next:SearchMode|undefined=!e.shiftKey&&key==="k"?"all":e.shiftKey?({f:"documents",o:"symbols",m:"modules",p:"actions"} as Record<string,SearchMode>)[key]:undefined;
   if(!next)return;
   if(opened.current&&next!=="all")return;
   // Never intercept native browser tab/print shortcuts.
   e.preventDefault();if(opened.current&&next==="all")close();else openSearch(next);
  };
  window.addEventListener("keydown",listener);return()=>window.removeEventListener("keydown",listener);
 },[openSearch,close]);
 const registerAction=useCallback((action:SearchAction)=>{setActions(old=>[...old.filter(a=>a.id!==action.id),action]);return()=>setActions(old=>old.filter(a=>a!==action))},[]);
 const globals=useMemo<SearchAction[]>(()=>{
  const pages=[["guide","Open developer guide","/book"],["reference","Open language reference","/reference"],["api","Open API reference","/reference/api"],["source","Open source browser","/source"],["atlas","Open semantic atlas","/atlas"],["diagrams","Open diagram catalogue","/diagrams"]];
  return [...pages.map(([id,title,href])=>({id:"navigation."+id,title,description:"Navigate to "+title.slice(5).toLowerCase(),keywords:[id,title],run:()=>router.push(href)})),
   {id:"appearance.light",title:"Switch to light theme",description:"Use the light color scheme",keywords:["appearance","theme","light"],run:()=>setTheme(true)},
   {id:"appearance.dark",title:"Switch to dark theme",description:"Use the dark color scheme",keywords:["appearance","theme","dark"],run:()=>setTheme(false)},
   {id:"appearance.toggle",title:"Toggle color theme",description:"Switch between light and dark",keywords:["appearance","theme","toggle"],run:()=>setTheme(!light)},
   {id:"navigation.copy-link",title:"Copy current page link",description:"Copy this page URL to the clipboard",keywords:["copy","link","url"],run:()=>navigator.clipboard.writeText(location.href)}];
 },[router,setTheme,light]);
 const controller=useMemo(()=>({openSearch,registerAction,light,setTheme}),[openSearch,registerAction,light,setTheme]);
 const decode=(s:string)=>s.split("/").map(x=>{try{return decodeURIComponent(x)}catch{return x}}).join("/");
 const active=path.startsWith("/source/")?decode(path.slice(8)):"",doc=path.startsWith("/book/")?decode(path.slice(6)):path==="/book"?"apps/telos-homepage/content/book/README.md":"";
 return <Context.Provider value={controller}>{children}<GlobalSearchDialog mode={mode} setMode={setMode} close={close} restore={restore} activeModule={active} activeDocument={doc} actions={[...globals,...actions]}/></Context.Provider>;
}
