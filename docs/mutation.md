```telos
init class ArgumentBinding<T> {  
  _key: Symbol  
  _name: String  
  _mode: PositionalMode  
  _decoder: Decoder<T>  
	
  mut _help: String  
  mut _hidden: Bool  
  
  init Self(_ key: Symbol, _ name: String, _ mode: PositionalMode, _ decoder: Decoder<T>) {  
    _key = key  
    _name = name  
    _mode = mode  
    _help = ""  
    _hidden = false  
    _decoder = decoder  
  }  
  
  key -> Symbol = _key  
  name -> String = _name  
  
  mut help(_ text: String) -> ArgumentBinding<T> { _help = text; self }  
	
  mut hidden -> ArgumentBinding<T> { _hidden = true; self }  
	
  decoder -> Decoder<T> = _decoder  
  
  spec -> PositionalSpec {  
    PositionalSpec(key: _key, name: _name, mode: _mode, help: _help, hidden: _hidden)  
  }  
}
```