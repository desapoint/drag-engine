// All normal UI-created runs deliberately choose and confirm their starter.
// Coordinates are Rust logical units. Caller supplies uniform setup click and
// responsive dealer click so tests exercise the actual canvas entry point.
async function purchaseStarter(click,row=0,mobile=false){
 await click(250,(mobile?205:273)+row*(mobile?121:104)+(mobile?57:45),900);
 await click(1690,1010,900);
 await click(1145,672,1200);
}
module.exports={purchaseStarter};
