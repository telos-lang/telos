import {NextRequest,NextResponse} from "next/server";
import {getSources} from "@/lib/source-content";
import {getContent} from "@/lib/content";

export function GET(request:NextRequest){
 const q=request.nextUrl.searchParams,path=q.get("path"),line=Number(q.get("line")),text=q.get("text");
 if(!path||!path.endsWith(".telos")||!Number.isSafeInteger(line)||line<1||!text||text.length>900)return NextResponse.json({error:"Invalid source association"},{status:400});
 // Never read a request-supplied filesystem path. Only expose source already present
 // in the publication-filtered catalogue or registered in the authored book.
 const module=getSources().modules.find(m=>m.id===path);
 const page=module?undefined:getContent().pages.find(p=>p.id===path&&p.kind==="source");
 const body=module?.body??page?.body;
 if(body===undefined)return NextResponse.json({error:"Unknown source"},{status:404});
 const rows=body.split(/\r?\n/);
 if(rows[line-1]?.trim()!==text)return NextResponse.json({error:"Stale source association"},{status:409});
 const start=Math.max(1,line-4),end=Math.min(rows.length,line+4);
 return NextResponse.json({path,line,sourceModule:!!module,rows:rows.slice(start-1,end).map((text,i)=>({line:start+i,text}))},{headers:{"Cache-Control":"no-store"}});
}
