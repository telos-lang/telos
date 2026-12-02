import {createContext,useContext,useState,type ReactNode} from "react";
import type {DiagramSourceLink,DiagramNavigation} from "@/lib/diagram-model";
type Selection={active:string|null;select:(id:string|null)=>void;links:DiagramSourceLink[];navigation:DiagramNavigation[]};
const Context=createContext<Selection>({active:null,select:()=>{},links:[],navigation:[]});
export function DiagramSelection({links,navigation,children}:{links:DiagramSourceLink[];navigation:DiagramNavigation[];children:ReactNode}){
 const [active,select]=useState<string|null>(null);
 return <Context.Provider value={{active,select,links,navigation}}>{children}</Context.Provider>;
}
export const useDiagramSelection=()=>useContext(Context);
