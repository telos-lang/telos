import {getContent} from "@/lib/content";
import {ApiReference} from "@/components/api-reference";
export const metadata={title:"Compiler API reference"};
export default async function Page({searchParams}:{searchParams:Promise<{package?:string;symbol?:string}>}){
 const params=await searchParams;return <ApiReference packages={getContent().api} initialPackage={params.package} initialSymbol={params.symbol}/>;
}
