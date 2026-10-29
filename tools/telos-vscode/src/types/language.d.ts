type TelosSymDescriptor = {
    name: TelosVar,
    type?: TelosSymDescriptor,
    isGlobal: boolean
}

type TelosTypeDescriptor = TelosSymDescriptor & {
    name: TelosTypeName,
    super?: TelosTypeDescriptor,
    type?: TelosTypeDescriptor,
    isGlobal: boolean,
    methods: TelosSigString[]
}

type TelosObjectDescriptor = TelosSymDescriptor & {
    name: TelosVar,
    type?: TelosTypeDescriptor,
    isGlobal: boolean,
    isLocal?: boolean
}

type TelosSigParam = {
    name: string
    type?: TelosTypeName
}

type TelosSig = {
    name: string
    type?: TelosTypeName
    parameters?: TelosSigParam[]
}

type TelosSigString = string

type TelosVar = string
type TelosTypeName = string
type TelosVars = {
    [key: TelosVar]: TelosTypeName
}

type TelosMethod = {
    signatureString: TelosSigString
    signature: TelosSig
}

type TelosType = {
    super?: TelosType
    type?: TelosType
    methods: TelosMethod[]
}

type TelosContext = {
    globals: TelosVars,
    locals: TelosVars,
    types: {[key: TelosTypeName]: TelosType}
}

type TelosGlobal = {
    context?: TelosContext
}