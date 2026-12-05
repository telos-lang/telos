import {NextRequest,NextResponse} from "next/server";
import {modes,type SearchMode} from "@/lib/search/model";
import {globalSearch} from "@/lib/search/search-service";
export const dynamic="force-dynamic";
export function GET(request:NextRequest){
 const p=request.nextUrl.searchParams,mode=p.get("mode")||"all";
 if(!modes.includes(mode as SearchMode))return NextResponse.json({error:"Invalid search mode"},{status:400});
 return NextResponse.json(globalSearch(mode as SearchMode,(p.get("q")||"").slice(0,160),(p.get("active")||"").slice(0,500),(p.get("document")||"").slice(0,500)));
}
