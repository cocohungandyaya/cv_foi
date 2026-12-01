pub struct Foimr{
	x:u32,
	y:u32,
	xtl:u32,
	xtr:u32,
	xbl:u32,
	xbr:u32,
	ytl:u32,
	ytr:u32,
	ybl:u32,
	ybr:u32,
	width:u32,
	height:u32,
	percentage:f64,
}
impl Foimr{
	///Get the center (x,y) location
	pub fn center(&self)->(u32,u32){
		(self.x,self.y)
	}
	///Get the Box outline Which means the 4 corner ((top-left),(top-right),(bottom-left),(bottom-right)) represent in also (x,y)
	pub fn corners(&self)->((u32,u32),(u32,u32),(u32,u32),(u32,u32)){
		((self.xtl,self.ytl),(self.xtr,self.ytr),(self.xbl,self.ybl),(self.xbr,self.ybr))
	}
	///Get the width and height of the matched image on image
	pub fn width_height(&self)->(u32,u32){
		(self.width,self.height)
	}
	///Get how alike they are
	pub fn match_percent(&self)->f64{
		self.percentage
	}
}
pub use std::io::Cursor;
pub use image::{DynamicImage::{self,ImageRgb8},ImageReader,RgbImage,Rgb};
///Create a smart auto-resize comparasion
pub fn new(_c_i:&[u8],_o_i:&[u8])->Result<String,image::error::ImageError>{
	let mut _compare_image:RgbImage=RgbImage::new(0,0);
	match ImageReader::new(Cursor::new(_c_i)).with_guessed_format()?.decode()?{
		ImageRgb8(i)=>{_compare_image=i;},
		_=>{},
	}
	let mut _original_image:RgbImage=RgbImage::new(0,0);
	match ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?{
		ImageRgb8(i)=>{_original_image=i;},
		_=>{},
	}
	//my pc is 1366,768 huh
	let mut _civ:Vec<Vec<Vec<u8>>>=Vec::new();
	let mut _oiv:Vec<Vec<Vec<u8>>>=Vec::new();
	for i in 0.._compare_image.height(){
		let mut _temp:Vec<Vec<u8>>=Vec::new();
		for j in 0.._compare_image.width(){
			match _compare_image.get_pixel(j,i){
				Rgb(i)=>{_temp.push(i.to_vec());},
				_=>{},
			}
		}
		_civ.push(_temp);
	}
	for i in 0.._original_image.height(){
		let mut _temp:Vec<Vec<u8>>=Vec::new();
		for j in 0.._original_image.width(){
			match _original_image.get_pixel(j,i){
				Rgb(i)=>{_temp.push(i.to_vec());},
				_=>{},
			}
		}
		_oiv.push(_temp);
	}
	//this use 1.45 seconds on test mode!? i think it might even be slower if i use python huh
	//cooked
	//uhh now try compare start from top corner pixel and if alike rate >80% then keep expanding and if not match then resize and redo the matching
	
	Ok(String::new())
}
#[cfg(test)]
mod test{
	use super::*;
	#[test]
	pub fn tester(){
		let x:&[u8]=include_bytes!("test1.png");
		let y:&[u8]=include_bytes!("test2.png");
		new(x,y);
	}
}
