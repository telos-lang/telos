import {getContent} from "@/lib/content";
import {diagramCatalogue} from "@/lib/diagram-catalogue.mjs";
import {DiagramCatalogue} from "@/components/diagrams/catalogue";
export const metadata={title:"Diagram catalogue"};
export default async function Page({searchParams}:{searchParams:Promise<{id?:string;q?:string;kind?:string;scope?:string}>}){
 const q=await searchParams;
 return <DiagramCatalogue key={JSON.stringify([q.id,q.q,q.kind,q.scope])} entries={diagramCatalogue(getContent())} initialId={q.id} initialQuery={q.q} initialKind={q.kind} initialScope={q.scope}/>;
}
