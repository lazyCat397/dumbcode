// officially re-wrote that fucking C donut shaped code in Rust
// LIVE RUST!

                           #![allow(non_snake_case)]
                       use std::io::{self,Write};const P:
                     &[u8]=b".,-~:;=!*#$@";fn sn(x: f32) ->
                   f32{ (x as f64).sin() as f32 } fn cs(x:f32)
                  -> f32 {(x as f64).cos() as f32}  fn sm(v:f32
                ,k:f64)->f32{(v as f64+k) as f32} #[rustfmt::skip]
             fn main() { let mut A: f32 = 0.0;let mut  B:f32=0.0;let 
            mut b = [b' '; 1760]; let mut z = [0.0f32; 1760]; let mut 
           out=io::stdout().lock(); out.write_all(b"\x1b[2J").unwrap();
          loop{b.fill(b' ');z .fill             (0.0);let mut j:f32=0.0;
         while(j as f64) < 6.28                   {let mut i:f32=0.0;while
        (i as f64)<6.28{let c=                     sn(i);let d=cs(j);let e
        =sn(A);let f=sn(j);let                      g=cs(A); let h =d+2.0;
        let D=1.0/(c*h*e+f*g+                       5.0);let l=cs(i);let m
        =cs(B);let n=sn(B);let                      t=c*h*g-f*e;let x=(40.0
        +30.0*D*(l*h*m-t*n))as                     i32;let y=(12.0+15.0*D*(l
        *h*n+t*m)) as i32;let o=                  (x+80*y)as usize;let N=(
         8.0 * ((f *e-c*d*g) *m-c*d*           e-f*g-l* d * n)) as i32;if
          22 > y&&y>0&&x>0&&80>x && D>z[o]{z[o]=D;b[o] = P.get(if N >0{
            N as usize}else{0}).copied().unwrap_or(0);}i=sm(i,0.02)}j=
            sm(j, 0.07); } let mut fr = Vec::with_capacity(1765); fr
              .extend_from_slice(b"\x1b[H");for k in 0..=1760usize
                {fr.push(if k%80 != 0{ b[k] } else {b'\n'}); }out
                  .write_all(&fr).unwrap();out.flush().unwrap();
                    A=sm(A,0.04);B=sm(B,0.02);}}/*************
                       *****####################****!!;:::~;
                        **~::==!!!!!*************!!!==::---
                          ....,=-------------------,*/



