pub const RUST: &str = r"
unit : innerAttr / item ;
item : outer* ( wiring / open / vis core ) ;
nested : outer* ( wiring / opened / vis inCore ) ;
open : 'pub' !pgroup core -> visible ;
opened : 'pub' !pgroup inCore -> visible ;
stmt : innerAttr / guard / nested / control / letStmt / typed / structLit / scope / stray / ( !RBRACE . ) ;
wiring : ( exported / vis ( useItem / external ) ) -> header ;
exported : 'pub' !pgroup useItem -> exposed ;
external : 'mod' module ';' -> item ;
outer : sign / ignore / plain -> header ;
innerAttr : !!( '#' '!' ) outer ;
structItem : quals ( 'struct' nominal gen? tupleFields head ';' / ( 'struct' / 'enum' / 'union' ) nominal head structTail ) -> item ;
member : outer* ( pubField / vis? slot / name ( fields / tupleFields / !LBRACE ) exprTail ) ;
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
shipment : 'type'? ( '*' ( 'as' alias )? / exports ) 'from' specifier assertion? endwire ;
exports : LBRACE ( outside ( ',' outside )* ','? )? RBRACE ;
outside : 'type'? ( IDENT 'as' alias / adopted ) ;
adopted : IDENT -> adopted ;
alias : name -> public ;
specifier : STRING / SINGLE ;
assertion : ( 'with' / 'assert' ) LBRACE ( pairAttr ( ',' pairAttr )* ','? )? RBRACE ;
pairAttr : ( IDENT / specifier ) ':' specifier ;
endwire : ';' / !!( BREAK / '<' '/' 'script' '>' ) ;
decorated : decorator+ 'export' 'default'? publishClass ;
classItem : decorator* classCore ;
classCore : 'abstract'? 'class' title? head body -> item ;
decorator : '@' ( path / pgroup ) pgroup? -> header ;
prop : decorator* ( ( 'public' / 'private' / 'protected' / 'readonly' / 'override' ) !':' !'?' !',' !RPAREN )* ;
";
