# cv_foi
**A lightweight multi-scale subimage matching crate without OpenCV. One function, zero config, zero fluff—trades raw speed for dead-simple use.**

# Example

```rs
fn main(){
  let subimage:&[u8]=include_bytes!("../examples/subimage.png");
  let image:&[u8]=include_bytes!("../examples/image.png");
  if let Some(result)=cv_foi::new(subimage,image).unwrap(){
    print!("{:?}",result);
  }
}
```
