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
pub use image::{DynamicImage::{self,ImageRgb8},ImageReader,RgbImage,Rgb,imageops::FilterType};
#[derive(Debug)]
struct comparator{
	ci:RgbImage,
	oi:RgbImage,
}
impl comparator{
	//boxed area,resize
	fn boxed_area(&self,xtc:usize,ytc:usize)->Option<comparator>{
		if (xtc+self.ci.width()as usize)<=self.oi.width() as usize && (ytc+self.ci.height()as usize)<=self.oi.height() as usize{
			return Some(comparator{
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
		let mut tcp:[u8;3];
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
				if 1.0-((((tcp[0]as i64-otcp[0]as i64)*(tcp[0]as i64-otcp[0]as i64)+(tcp[1]as i64-otcp[1]as i64)*(tcp[1]as i64-otcp[1]as i64)+(tcp[2]as i64-otcp[2]as i64)*(tcp[2]as i64-otcp[2]as i64))as f64).sqrt()/((3*(255*255))as f64).sqrt())>=0.8{
					matches.push((((j-self.ci.width()/2) as usize),(i-self.ci.height()/2) as usize));
				}
			}
		}
		matches
	}
}
///Create a smart auto-resize comparator
pub fn new(_c_i:&[u8],_o_i:&[u8])->Result<String,image::error::ImageError>{
	//all common size: 2.0,,1.75,1.5,1.25,1,0.75,0.5,0.25
	//i can actually resize it before everything huh
	let current_image=ImageReader::new(Cursor::new(_c_i)).with_guessed_format()?.decode()?;
	let size_2=comparator{
		ci:current_image.resize(current_image.to_rgb8().width()*2,current_image.to_rgb8().height()*2,FilterType::Lanczos3).to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	let size_175=comparator{
		ci:current_image.resize((((current_image.to_rgb8().width())as f64)*1.75)as u32,(((current_image.to_rgb8().height())as f64)*1.75)as u32,FilterType::Lanczos3).to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	let size_15=comparator{
		ci:current_image.resize((((current_image.to_rgb8().width())as f64)*1.5)as u32,(((current_image.to_rgb8().height())as f64)*1.5)as u32,FilterType::Lanczos3).to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	let size_125=comparator{
		ci:current_image.resize((((current_image.to_rgb8().width())as f64)*1.25)as u32,(((current_image.to_rgb8().height())as f64)*1.25)as u32,FilterType::Lanczos3).to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	let size_1=comparator{
		ci:current_image.to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	let size_75=comparator{
		ci:current_image.resize((((current_image.to_rgb8().width())as f64)*0.75)as u32,(((current_image.to_rgb8().height())as f64)*0.75)as u32,FilterType::Lanczos3).to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	let size_5=comparator{
		ci:current_image.resize((((current_image.to_rgb8().width())as f64)*0.5)as u32,(((current_image.to_rgb8().height())as f64)*0.5)as u32,FilterType::Lanczos3).to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	let size_25=comparator{
		ci:current_image.resize((((current_image.to_rgb8().width())as f64)*0.25)as u32,(((current_image.to_rgb8().height())as f64)*0.25)as u32,FilterType::Lanczos3).to_rgb8(),
		oi:ImageReader::new(Cursor::new(_o_i)).with_guessed_format()?.decode()?.to_rgb8(),
	};
	Ok(String::new())
}
#[cfg(test)]
mod test{
	use super::*;
	#[test]
	pub fn tester(){
		let x:&[u8]=include_bytes!("test1.png");
		let y:&[u8]=include_bytes!("test2.png");
		new(y,x);
	}
}
