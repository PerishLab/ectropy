pub const RUST: &str = r"
unit : innerAttr / item ;
item : outer* ( wiring / vis core ) ;
nested : outer* ( wiring / vis inCore ) ;
stmt : innerAttr / guard / nested / control / letStmt / typed / structLit / scope / stray / ( !RBRACE . ) ;
wiring : vis ( useItem / external ) -> header ;
external : 'mod' name ';' -> item ;
outer : sign / ignore / plain -> header ;
innerAttr : !!( '#' '!' ) outer ;
structItem : quals ( 'struct' name gen? tupleFields head ';' / ( 'struct' / 'enum' / 'union' ) name head structTail ) -> item ;
member : outer* vis? name ( ':' typeTail / ( fields / tupleFields / !LBRACE ) exprTail ) ;
tupleFields : LPAREN ( tupleField ( ',' tupleField )* ','? )? RPAREN ;
tupleField : outer* vis ( sgroup / group / !',' !RPAREN . )+ ;
";

pub const PYTHON: &str = r"
simple : imports / assignItem / flowItem / plainItem ;
inline : ( imports / rest NEWLINE ) -> scope ;
imports : importLine+ rest? NEWLINE ;
importLine : importHead ( ';' / !!NEWLINE ) -> header ;
importHead : ( 'from' origin 'import' ( LPAREN ports RPAREN / '*' / ports ) / 'import' ports ) -> item ;
origin : '.'+ ( !'import' path )? / path ;
ports : port ( ',' port )* ','? ;
overMark : '@' ( 'typing' '.' )? 'override' NEWLINE -> header ;
decorator : '@' ( pgroup / bgroup / dgroup / !';' scalar )+ NEWLINE -> header ;
";

pub const WEB: &str = r"
item : wiring / decorated / importItem / exportItem / fnItem / typeItem / interfaceItem / classItem / declItem / ambient / control / assignItem / callItem / lineItem / scope / bare ;
wiring : ( inbound / outbound ) -> header ;
inbound : 'import' ( ( ( 'type' intake 'from' / intake 'from' ) specifier / specifier ) assertion? / ( 'type' binding / binding ) ) endwire -> item ;
binding : name '=' ( 'require' LPAREN specifier RPAREN / path ) ;
outbound : 'export' shipment -> item ;
shipment : 'type'? ( '*' ( 'as' name )? / exports ) 'from' specifier assertion? endwire ;
exports : LBRACE ( port ( ',' port )* ','? )? RBRACE ;
specifier : STRING / SINGLE ;
assertion : ( 'with' / 'assert' ) LBRACE ( pairAttr ( ',' pairAttr )* ','? )? RBRACE ;
pairAttr : ( IDENT / specifier ) ':' specifier ;
endwire : ';' / !!( BREAK / '<' '/' 'script' '>' ) ;
decorated : decorator+ 'export' 'default'? classItem ;
classItem : decorator* classCore ;
classCore : 'abstract'? 'class' title? head body -> item ;
decorator : '@' ( path / pgroup ) pgroup? -> header ;
prop : decorator* ( ( 'public' / 'private' / 'protected' / 'readonly' / 'override' ) !':' !'?' !',' !RPAREN )* ;
";
