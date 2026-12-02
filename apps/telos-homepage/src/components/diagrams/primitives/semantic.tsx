import {DeclarationIcon} from "../../declaration-icon";
import {useDiagramSelection} from "../core/selection";
import type {DiagramCard} from "@/lib/diagram-model";

import {TypeExpression} from "../../semantic-graph/type-expression";
export {TypeExpression} from "../../semantic-graph/type-expression";
const icons:Record<string,string>={class:"class",metaclass:"metaclass",data:"product-data",value:"object",shape:"type",trait:"trait",protocol:"protocol",callable:"method",static:"let",family:"method",method:"method",evidence:"conformance",object:"object"};
export function SemanticNode({card,element,children}:{card:DiagramCard;element?:string;children?:React.ReactNode}){
 const {active,select,links,navigation}=useDiagramSelection();
 const linked=element&&(links.some(l=>l.element===element)||navigation.some(n=>n.element===element));
 const typed=card.kind&&card.kind!=="neutral";
 return <div className="doc-diagram-node" data-tone={card.kind??"neutral"} data-source-selected={!!element&&active===element}>
  {typed&&<span className="doc-diagram-kind"><DeclarationIcon kind={icons[card.kind!]??card.kind!}/>{card.kind}</span>}
  {linked?<button type="button" className="doc-diagram-node-label doc-source-node-button" aria-pressed={active===element} onClick={()=>select(active===element?null:element!)}><TypeExpression value={card.label}/></button>:<span className="doc-diagram-node-label">{typed?<TypeExpression value={card.label}/>:card.label}</span>}
  {card.detail&&<span className="doc-diagram-detail">{card.detail}</span>}{children}
 </div>;
}
