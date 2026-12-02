import {Box,Layers,Diamond,ListChecks,Shapes,Braces,Ruler,Blocks,FileCode2,Package,Link2,ArrowDownLeft,ArrowUpRight,SquareDot,type LucideIcon} from "lucide-react";

// Structural declarations use familiar pictograms; syntax-specific declarations
// use compact Telos glyphs. Both use the same size, stroke and color contract.
type Visual={path?:string;icon?:LucideIcon;color:string;label:string};
const visual=(path:string,color:string,label:string):Visual=>({path,color,label});
const pictogram=(icon:LucideIcon,color:string,label:string):Visual=>({icon,color,label});
const declarations:Record<string,Visual>={
 class:pictogram(Box,"decl-class","Class"),
 metaclass:pictogram(Layers,"node-metaclass","Metaclass"),
 object:pictogram(Diamond,"decl-class","Object"),
 data:pictogram(Diamond,"decl-data","Data"),
 "product-data":visual("M4 4.5H16V15.5H4Z M9 4.5V15.5","decl-data-product","Product data"),
 "sum-data":pictogram(Shapes,"decl-data-sum","Sum data"),
 variant:pictogram(Diamond,"decl-data-variant","Variant"),
 trait:visual("M3.5 6H7.5V4.8C7.5 1.8 12.5 1.8 12.5 4.8V6H16.5V9.5H15.3C12.6 9.5 12.6 13.5 15.3 13.5H16.5V16.5H3.5Z","decl-trait","Trait"),
 protocol:pictogram(ListChecks,"decl-protocol","Protocol"),
 type:visual("M3 5H11 M7 5V15 M12.5 9H17 M12.5 12.5H17","decl-type","Type"),
 "associated-type":pictogram(Braces,"tok-associated","Associated type"),
 "type parameter":visual("M5 5L2 10L5 15 M15 5L18 10L15 15 M7.5 6H12.5 M10 6V14","tok-generic","Type parameter"),
 measure:pictogram(Ruler,"tok-unit","Measure"),
 attribute:visual("M13 10V12C13 14 16 14 16.8 11.5C18.4 6.8 14.6 3 10 3C5.8 3 2.7 6 2.7 10S5.8 17 10 17C11.5 17 12.9 16.6 14 16 M13 10C13 8.3 11.7 7 10 7S7 8.3 7 10S8.3 13 10 13S13 11.7 13 10Z M13 7V10","tok-attribute","Attribute"),
 fn:visual("M14.5 4C11 2.5 10.3 5 9.5 8L7.5 14C7 16 5.7 17 3.8 16 M5.5 8.5H13","tok-selector","Module function"),
 method:visual("M14 4C10.5 2.5 9.8 5 9 8L7 14C6.5 16 5.2 17 3.3 16 M5 8.5H12.5 M16 13V14","tok-selector","Method"),
 associated:visual("M13 4C9.5 2.5 8.8 5 8 8L6 14C5.5 16 4.2 17 2.3 16 M4 8.5H11.5 M15 3H17 M16 2V4","tok-selector","Class method"),
 initializer:visual("M10 3L17 7V13L10 17L3 13V7Z M7 10H13 M10 7V13","tok-selector","Initializer"),
 property:visual("M6 4.5H14C15.7 4.5 16.5 5.3 16.5 7V13C16.5 14.7 15.7 15.5 14 15.5H6C4.3 15.5 3.5 14.7 3.5 13V7C3.5 5.3 4.3 4.5 6 4.5Z M9 10H11","tok-property","Property getter"),
 setter:visual("M6 4.5H14C15.7 4.5 16.5 5.3 16.5 7V13C16.5 14.7 15.7 15.5 14 15.5H6C4.3 15.5 3.5 14.7 3.5 13V7C3.5 5.3 4.3 4.5 6 4.5Z M7.5 8H12.5 M7.5 12H12.5","tok-property","Property setter"),
 subscript:visual("M7 3H4V17H7 M13 3H16V17H13 M9 10H11","tok-selector","Subscript"),
 "subscript setter":visual("M7 3H4V17H7 M13 3H16V17H13 M8 8H12 M8 12H12","tok-property","Subscript setter"),
 field:visual("M7 4L5 16 M15 4L13 16 M3 8H17 M3 12H17","tok-field","Field"),
 component:pictogram(SquareDot,"decl-data-component","Product component"),
 const:visual("M5 4V16H15 M10 6H15 M10 9H15","tok-field","Constant"),
 let:visual("M5 4V16H15 M10 6H15 M10 9H15","tok-field","Constant"),
 var:visual("M4 5L8 16L12 5 M14 16H17","tok-field","Variable"),
 parameter:visual("M4 4H7 M4 4V16 M4 16H7 M9 6H15 M9 10H13 M9 14H15","tok-label","Parameter"),
 local:visual("M5 5L10 15L15 5 M7 17H13","tok-label","Local binding"),
 conformance:pictogram(Link2,"impl-trait","Trait implementation"),
 extension:visual("M4 4H11V16H4Z M13 10H18 M15.5 7.5V12.5","impl-inherent","Inherent implementation"),
 import:pictogram(ArrowDownLeft,"tok-modifier","Import"),
 export:pictogram(ArrowUpRight,"tok-modifier","Export"),
 expose:pictogram(ArrowUpRight,"tok-modifier","Exposure"),
 namespace:pictogram(Blocks,"link","Module"),
 module:pictogram(Blocks,"link","Module"),
 "inner-package":pictogram(Package,"link","Package namespace"),
 file:pictogram(FileCode2,"muted-foreground","Source file"),
 package:pictogram(Package,"tok-type-decl","Package"),
};
const fallback=visual("M10 3L17 10L10 17L3 10Z","muted-foreground","Declaration");
function symbolicOperator(kind:string,name?:string){
 if(!name||!["method","associated","fn","property"].includes(kind))return undefined;
 const base=name.replace(/^Self\./,"");
 return /^[+\-*/%<>=!~&|^]+$/.test(base)?base:undefined;
}
export function declarationVisualKind(kind:string,selectorKind?:string,isAttribute?:boolean,dataForm?:"product"|"sum"){
 if(isAttribute)return "attribute";
 if(kind==="data"&&dataForm)return dataForm+"-data";
 if(selectorKind==="initializer")return "initializer";
 if(selectorKind==="setter")return "setter";
 if(selectorKind==="getter"&&kind!=="variant")return "property";
 if(selectorKind==="subscript setter")return "subscript setter";
 if(selectorKind==="subscript getter")return "subscript";
 return kind;
}
export function DeclarationIcon({kind,name,selectorKind,isAttribute=false,dataForm,large=false}:{kind:string;name?:string;selectorKind?:string;isAttribute?:boolean;dataForm?:"product"|"sum";large?:boolean}){
 const operator=(!isAttribute&&selectorKind!=="setter")?symbolicOperator(kind,name):undefined;
 const role=operator?"operator":declarationVisualKind(kind,selectorKind,isAttribute,dataForm);
 const v=operator?visual("","tok-selector","Operator "+operator):declarations[role]||fallback;
 const label=operator?v.label:declarations[role]?v.label:kind;
 const Icon=v.icon;
 return <span className={"declaration-icon "+(large?"symbol-kind":"source-kind")} data-declaration-kind={role} data-operator={operator} title={label} aria-label={label} role="img" style={{color:"var(--"+v.color+")"}}>
  {operator?<svg className="telos-operator-glyph" viewBox="0 0 20 20" width={large?25:19} height={large?25:19} aria-hidden="true"><text x="10" y="10.5" dominantBaseline="central" textAnchor="middle" fill="currentColor" fontFamily="var(--font-mono)" fontWeight="650" fontSize={operator.length===1?16:operator.length===2?13:11} textLength={operator.length>1?17:undefined} lengthAdjust={operator.length>1?"spacingAndGlyphs":undefined}>{operator}</text></svg>:Icon?<Icon size={large?18:15} strokeWidth={1.9} aria-hidden="true"/>:<svg className="telos-declaration-glyph" viewBox="0 0 20 20" width={large?18:15} height={large?18:15} fill="none" stroke="currentColor" strokeWidth={1.7} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d={v.path}/></svg>}
 </span>;
}
