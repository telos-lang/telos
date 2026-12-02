import {NextRequest,NextResponse} from "next/server";
import {getSources,getSourceSearch} from "@/lib/source-content";

export const dynamic="force-dynamic";
export function GET(request:NextRequest){
 const params=request.nextUrl.searchParams;
 const mode=params.get("mode")==="files"?"files":"symbols";
 const query=(params.get("q")||"").slice(0,160);
 const active=(params.get("active")||"").slice(0,500);
 return NextResponse.json(getSourceSearch(getSources(),mode,query,active));
}
