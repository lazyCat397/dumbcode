// checking if this happens
const ARR = [1, 2, 3]
let copy = arr

copy.reverse()
console.log(copy, ARR) // [ 3, 2, 1 ] [ 3, 2, 1 ]

copy[2] = 0
console.log(copy, ARR) // [ 3, 2, 0 ] [ 3, 2, 0 ]

// so const is not const with arrays...
// alright, frick this, imma make consts completely still in spg

/* 
 * const ARR = [1, 2, 3]
 * let cop = ARR
 * 
 * cop.reverse()
 * // error[E0300]: cannot modify a const value (it is read-only);
 * // use .copy() to change a copy
 * 
 * println(cop) // never even runs
 * 
 * oh wait, its already there, yeah, forget abt it
 */