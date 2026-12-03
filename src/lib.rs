//!A lightweight multi-scale subimage matching crate without OpenCV. One function, zero config, zero fluff---trades raw speed for dead-simple use.
//!
//!# Example
//!
//!```no_run
//!fn main(){
//!	let subimage:&[u8]=include_bytes!("../examples/subimage.png");
//!	let image:&[u8]=include_bytes!("../examples/image.png");
//!	if let Some(result)=cv_foi::new(subimage,image).unwrap(){
//!		print!("{:?}",result);
//!	}
//!}
//!```
///The matching result
#[derive(Debug,Clone,Copy)]
pub struct Foimr{
	///this show the top left corner x axis
	pub x:u32,
	///this show the top left corner y axis
	pub y:u32,
	pub width:u32,
	pub height:u32,
	///this show the matching rate
	pub percentage:f64,
}
impl Foimr{
	///Get the center (x,y) location
	pub fn center(&self)->(u32,u32){
		(self.x+(self.width/2),self.y+(self.height/2))
	}
	///Get the width and height of the subimage
	pub fn dimensions(&self)->(u32,u32){
		(self.width,self.height)
	}
}
use std::io::Cursor;
use image::{ImageReader,RgbImage,Rgb,imageops::FilterType};
#[derive(Debug,Clone)]
struct Comparator{
	ci:RgbImage,
	oi:RgbImage,
}
impl Comparator{
	//boxed area,resize
	fn boxed_area(&self,xtc:usize,ytc:usize)->Option<Comparator>{
		if (xtc+self.ci.width()as usize)<=self.oi.width() as usize && (ytc+self.ci.height()as usize)<=self.oi.height() as usize{
			return Some(Comparator{
				ci:self.ci.clone(),
				oi:RgbImage::from_vec(
					self.ci.width(),
					self.ci.height(),
					{
						let mut temp:Vec<u8>=Vec::new();
						for i in ytc..ytc+self.ci.height()as usize{
							for j in xtc..xtc+self.ci.width()as usize{
								match self.oi.get_pixel(j as u32,i as u32){
									Rgb(i)=>{temp.push(i[0]);temp.push(i[1]);temp.push(i[2]);}
								}
							}
						}
						temp
					}
				).unwrap()
			})
		}
		return None
	}
	//return each top corner pixel location if the middle pixel matches>80%
	//1-(sqrt((R1-R2)^2+(G1-G2)^2+(B1-B2)^2)/sqrt(3(255^2)))
	//1.0-((((tcp[0]as i64-otcp[0]as i64)*(tcp[0]as i64-otcp[0]as i64)+(tcp[1]as i64-otcp[1]as i64)*(tcp[1]as i64-otcp[1]as i64)+(tcp[2]as i64-otcp[2]as i64)*(tcp[2]as i64-otcp[2]as i64))as f64).sqrt()/((3*(255*255))as f64).sqrt())
	fn possible_matches(&self)->Vec<(usize,usize)>{
		let tcp:[u8;3];
		let mut otcp:[u8;3];
		let mut matches:Vec<(usize,usize)>=Vec::new();
		match self.ci.get_pixel(self.ci.width()/2,self.ci.height()/2){
			Rgb(i)=>{tcp=*i;},
		}
		for i in (self.ci.height()/2)..(self.oi.height()-self.ci.height()/2){
			for j in (self.ci.width()/2)..(self.oi.width()-self.ci.width()/2){
				match self.oi.get_pixel(j as u32,i as u32){
					Rgb(i)=>{otcp=*i;},
				}//here calculate the similarity using the formula above
				if self.compare(&tcp,&otcp)>=0.8{
					matches.push((((j-self.ci.width()/2) as usize),(i-self.ci.height()/2) as usize));
				}
			}
		}
		matches
	}//make compare and box_compare
	fn compare(&self,t1:&[u8;3],t2:&[u8;3])->f64{
		1.0-((((t1[0]as i64-t2[0]as i64)*(t1[0]as i64-t2[0]as i64)+(t1[1]as i64-t2[1]as i64)*(t1[1]as i64-t2[1]as i64)+(t1[2]as i64-t2[2]as i64)*(t1[2]as i64-t2[2]as i64))as f64).sqrt()/((3*(255*255))as f64).sqrt())
	}//compare whole box area and this is for in-in
	fn box_compare(&self)->f64{
		let mut tp:[u8;3];
		let mut op:[u8;3];
		let mut rate:Vec<f64>=Vec::new();
		//basically what i do here will be compare all pixel rgb and get the mean percentage
		for i in 0..self.ci.height(){
			for j in 0..self.ci.width(){
				match self.ci.get_pixel(j,i){
					Rgb(i)=>{tp=*i;}
				}
				match self.oi.get_pixel(j,i){
					Rgb(i)=>{op=*i;}
				}
				rate.push(self.compare(&tp,&op));
			}
		}//calculate the mean
		rate.iter().sum::<f64>()/rate.len()as f64
	}
}
use std::error::Error;
///Create a new smart auto-resize comparator and give a list of all match result sorted in descending order
///
///# Examples
///
///```
///let subimage:&[u8]=include_bytes!("../examples/subimage.png");
///let image:&[u8]=include_bytes!("../examples/image.png");
///
///if let Some(result)=cv_foi::new(subimage,image).unwrap(){
///	print!("{:?}",result);
///}
///```
pub fn new(_c_i:&[u8],_o_i:&[u8])->Result<Option<Vec<Foimr>>,Box<dyn Error>>{
	//all common size: 2.0,,1.75,1.5,1.25,1,0.75,0.5,0.25
	//i can actually resize it before everything huh
	let current_image=ImageReader::new(Cursor::new(_c_i)).with_guessed_format()?.decode()?;
	let mut size=Comparator{
		ci:current_image.to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	if size.ci.width()>size.oi.width() || size.ci.height()>size.oi.height(){
		return Err("Error!...subimage size should be smaller or equal to image size".into());
	}
	let mut tresult:Vec<Foimr>=Vec::new();
	for (i,j) in size.possible_matches(){
		tresult.push(
			Foimr{
				x:i as u32,
				y:j as u32,
				width:size.ci.width(),
				height:size.ci.height(),
				percentage:{
					match size.boxed_area(i,j){
						Some(i)=>{i.box_compare()},
						None=>{0.0_f64},
					}
				}
			}
		);
	}
	tresult.sort_by(|a,b|b.percentage.total_cmp(&a.percentage));
	if !tresult.is_empty()&&tresult[0].percentage<0.9{
		let size_v:Vec<f64>=vec![1.25,0.75,1.5,0.5,1.75,0.25,2.0];
		for s in size_v{
			tresult=Vec::new();
			size=Comparator{
				ci:current_image.resize((((current_image.to_rgb8().width())as f64)*s)as u32,(((current_image.to_rgb8().height())as f64)*s)as u32,FilterType::Lanczos3).to_rgb8(),
				oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
			};
			if size.ci.width()>size.oi.width() || size.ci.height()>size.oi.height(){
				continue
			}
			for (i,j) in size.possible_matches(){
				tresult.push(
					Foimr{
						x:i as u32,
						y:j as u32,
						width:size.ci.width(),
						height:size.ci.height(),
						percentage:{
							match size.boxed_area(i,j){
								Some(i)=>{i.box_compare()},
								None=>{0.0_f64},
							}
						}
					}
				);
			}
			tresult.sort_by(|a,b|b.percentage.total_cmp(&a.percentage));
			if !tresult.is_empty()&&tresult[0].percentage>=0.9{
				return Ok(Some(tresult))
			}
		}
		return Ok(None)
	}else{return Ok(Some(tresult))}
}
#[cfg(test)]
mod test{
	use super::*;
	#[test]
	fn tester(){
		let y:&[u8]=include_bytes!("test2.png");
		let x:&[u8]=include_bytes!("test1.png");
		print!("{:?}",new(y,x).unwrap().unwrap()[0].center());
	}
}
