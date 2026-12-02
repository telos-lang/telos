import type {SourceCatalog,SourceNavigation,SourceSearchItem,SourceEntry} from "./source-model";
import type {Atlas} from "./model";
export function createSourceNavigation(catalog:SourceCatalog,atlas?:Atlas):{navigationFor(id:string):SourceNavigation;searchCatalogue(mode:"symbols"|"files"):SourceSearchItem[];outlineFor(id:string):SourceEntry[]};
