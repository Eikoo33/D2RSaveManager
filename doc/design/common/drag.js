// Floating item cards can be moved: press the band at the top of the card (owner and place) and drag.
// The card keeps its new place until it is closed. It never leaves the window.
// Only a floating card (class float) moves. The column of the Items tab and of the Items sub-tab of a sheet is
// part of its page: it does not move.
// The card of a collection entry moves the same way: its handle is its head (picture and name).
[['.cardcol.float', '.cwhere'], ['.c-card:not(.docked)', '.c-card-head']].forEach(function (kind) {
  document.querySelectorAll(kind[0]).forEach(function (col) { movable(col, col.querySelector(kind[1])); });
});
function movable(col, grip) {
  if (!grip) return;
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
}
