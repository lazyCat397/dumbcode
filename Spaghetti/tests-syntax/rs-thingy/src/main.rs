let str = String::from("hello");

fn main() {
    println!("hi");
}
// this does not compile unless i have 'static' on the str
// maybe ill add "global" to spg and make access easier... maybe
// still, taking references from rust is somewhat cool for me.

/*
 * global const V = "hi";
 * fn usesGlobal() {
 *     println(V + "!");
 * }
 * 
 * usesGlobal();
 * 
 * I think i'll make it so `global` rules out everything.
 * 
 * fn hasGlobal() {
 *     let message = "hello";
 * 
 *     global fn globalInnerHelper() {
 *         println(message);
 *     }
 * }
 * 
 * hasGlobal();         // "hello"
 * globalInnerHelper(); // "hello"
 * 
 * a bit useless, but still, idk
 * maybe...oh wait, but then, how would `message` be kept alive?
 * alright, following this, then it means that a
 * global means that a declaration escapes its lexical scope
 * functions, variables, constants, structs, enums... damn thats a lot of things...
 * 
 * i think i'll have to force inner functions to refer to other global scope things.
 * 
 * fn hasGlobal() {
 *     global let message = "hello";
 * 
 *     global fn globalInnerHelper() {
 *         println(message);
 *     }
 * }
 * 
 * hasGlobal();         // "hello"
 * globalInnerHelper(); // "hello"
 * 
 * damn, should i make global un-public-able?
 * 
 * public global fn hasGlobal() {
 *     let message = "hello";
 * 
 *     global fn globalInnerHelper() {
 *         println(message);
 *     }
 * }
 * 
 * hasGlobal();         // "hello"
 * globalInnerHelper(); // "hello"
 * 
 * i dont think this would work
 * alright, global scope things CANNOT be exported or imported by others as like...
 * imported/attached functions and things already are top level, and can be called anywhere
 * 
 * oh, nonono, fuck, forget about this
 * i forgot everything top level can be accessed by the things after it
 * god, im so dumb
 * 
 * alright, no `global`, it would be SO redundant and SO much work, fuck it :sob:
 */

 