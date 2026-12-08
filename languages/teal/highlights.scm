; Adapted from euclidianAce/tree-sitter-teal queries/highlights.scm (MIT),
; with Neovim capture names mapped to the ones Zed themes style.
; Later patterns win over earlier ones for the same node.

;; Primitives
(identifier) @variable
((identifier) @variable.special
	(#eq? @variable.special "self"))
(boolean) @boolean
(comment) @comment
(shebang_comment) @comment
(nil) @constant.builtin
(number) @number
(string) @string
(escape_sequence) @string.escape
(format_specifier) @string.escape
(varargs "..." @constant.builtin)

[ "(" ")" "[" "]" "{" "}" ] @punctuation.bracket
[ "," "." ":" ";" ] @punctuation.delimiter
(table_constructor ["{" "}"] @constructor)

(index key: (identifier) @property)
(table_entry key: (identifier) @property)

;; Keywords
[
	"if" "then" "elseif" "else"
	"for" "while" "repeat" "until"
	"in" "local" "return" "do" "end"
	(break) (goto)
] @keyword
(label) @label

; `global` is only a keyword in declarations
(var_declaration "global" @keyword)
(type_declaration "global" @keyword)
(function_statement "global" @keyword)
(record_declaration "global" @keyword)
(interface_declaration "global" @keyword)
(enum_declaration "global" @keyword)

(macroexp_statement "macroexp" @keyword)

;; Operators
(bin_op (op) @operator)
(unary_op (op) @operator)
"=" @operator
"as" @keyword.operator

;; Functions
(function_statement "function" @keyword)
(anon_function "function" @keyword)
(function_body "end" @keyword)

(function_statement
	name: (identifier) @function)
(table_function_name entry: (identifier) @function)
(table_function_name method: (identifier) @function)

(arg name: (identifier) @variable.parameter)
(function_signature
	(arguments
		. (arg name: (identifier) @variable.special))
	(#eq? @variable.special "self"))

(typeargs
	"<" @punctuation.bracket
	">" @punctuation.bracket)
(typearg name: (identifier) @type)
(typearg "is" @keyword)

(function_call
	(identifier) @function . (arguments))
(function_call
	(index (_) key: (identifier) @function) . (arguments))
(function_call
	(method_index (_) key: (identifier) @function) . (arguments))

;; Types
(record_declaration
	"record" @keyword
	name: (identifier) @type)
(interface_declaration
	"interface" @keyword
	name: (identifier) @type)
(enum_declaration
	"enum" @keyword
	name: (identifier) @type)
(anon_record "record" @keyword)
(anon_interface "interface" @keyword)

(typedef
	"type" @keyword
	name: (identifier) @type)
(type_declaration "type" @keyword)
(type_declaration name: (identifier) @type)

(macroexp_declaration "macroexp" @keyword)
(metamethod "metamethod" @keyword)
(record_body "is" @keyword)
(interface_body "is" @keyword)

(field key: (identifier) @property)
(metamethod name: (identifier) @function)
(enum_body (string) @variant)

(simple_type name: (identifier) @type)
(type_index) @type
(type_union "|" @operator)

; Core types get their own capture so themes can tell them apart from
; user-defined ones (falls back to @type in themes that don't style it).
(simple_type
	name: (identifier) @type.builtin
	(#any-of? @type.builtin
		"any" "boolean" "integer" "number" "string" "thread" "nil"))
(userdata) @type.builtin
(function_type "function" @type.builtin)

;; Variables
(var_declaration
	declarators: (var_declarators
		(var name: (identifier) @variable)))
(var_declaration
	declarators: (var_declarators
		(var
			"<" @punctuation.bracket
			. attribute: (attribute) @attribute
			. ">" @punctuation.bracket)))
