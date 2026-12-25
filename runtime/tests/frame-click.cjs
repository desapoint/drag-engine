// Canvas controls are laid out by egui, not DOM widgets. Allow frame
// boundaries for movement and navigation, but keep a normal short click:
// holding down across slow software-rendered frames can become a long press.
function frameClick(page, defaultWait = 850) {
  const frames = (count) => page.evaluate(n => new Promise(resolve => {
    const next = () => (--n === 0 ? resolve() : requestAnimationFrame(next));
    requestAnimationFrame(next);
  }), count);
  return async (x, y, ms = defaultWait) => {
    await frames(2);
    await page.mouse.move(x, y);
    await frames(2);
    const start = Date.now();
    await page.mouse.click(x, y, {delay: 10});
    if (process.env.FRAME_CLICK_TRACE) console.log('click', x, y, Date.now()-start);
    await frames(3);
    await page.waitForTimeout(ms);
  };
}
module.exports = {frameClick};
