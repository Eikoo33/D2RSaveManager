// Floating item cards can be moved: press the band at the top of the card (owner and place) and drag.
// The card keeps its new place until it is closed. It never leaves the window.
// A column that sits in the flow of its page (the Items sub-tab of a sheet) does not move.
document.querySelectorAll('.cardcol').forEach(function (col) {
  var grip = col.querySelector('.cwhere');
  if (!grip || getComputedStyle(col).position !== 'absolute') return;
  col.classList.add('movable');
  var dx = 0, dy = 0;
  grip.addEventListener('pointerdown', function (down) {
    if (down.target.closest('button, a')) return;
    var zoom = parseFloat(getComputedStyle(document.body).getPropertyValue('--z')) || 1;
    var startX = down.clientX, startY = down.clientY, fromX = dx, fromY = dy;
    var box = col.getBoundingClientRect();
    grip.setPointerCapture(down.pointerId);
    col.classList.add('dragging');
    function move(e) {
      // the move stops at the edges of the window
      var mx = Math.min(Math.max(e.clientX - startX, -box.left), innerWidth - box.right);
      var my = Math.min(Math.max(e.clientY - startY, -box.top), innerHeight - box.bottom);
      dx = fromX + mx / zoom; dy = fromY + my / zoom;
      col.style.transform = 'translate(' + dx + 'px, ' + dy + 'px)';
    }
    function up() {
      col.classList.remove('dragging');
      grip.removeEventListener('pointermove', move);
      grip.removeEventListener('pointerup', up);
    }
    grip.addEventListener('pointermove', move);
    grip.addEventListener('pointerup', up);
    down.preventDefault();
  });
});
