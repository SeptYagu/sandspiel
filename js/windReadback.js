// The solver produces RGBA8 wind bytes in the currently bound framebuffer.
// Keep at most one outstanding GPU transfer, without blocking the normal path.
export function createWindReadback(gl, width, height, asynchronous, deliver) {
  const pack = gl.PIXEL_PACK_BUFFER;
  let buffer = asynchronous ? gl.createBuffer() : null;
  let fence = null;
  let flushed = false;
  let pending = null;
  if (buffer) {
    gl.bindBuffer(pack, buffer);
    gl.bufferData(pack, width * height * 4, gl.STREAM_READ);
  }

  const read = destination =>
    gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, destination);

  const useSynchronousRead = () => {
    if (fence) gl.deleteSync(fence);
    fence = null;
    gl.bindBuffer(pack, null);
    gl.deleteBuffer(buffer);
    buffer = null;
    pending = null;
  };

  // Playback calls take after the CPU step, just before the next solve.
  // This preserves the original lag while making the last complete
  // velocity/pressure support available for this step's work bounds.
  function take(winds) {
    if (!fence || gl.isContextLost()) return false;
    const status = gl.clientWaitSync(fence, 0, 0);
    if (status === gl.TIMEOUT_EXPIRED) return false;
    if (status !== gl.ALREADY_SIGNALED && status !== gl.CONDITION_SATISFIED) {
      useSynchronousRead();
      return false;
    }
    gl.getBufferSubData(pack, 0, winds);
    gl.deleteSync(fence);
    fence = null;
    if (deliver) deliver(winds, pending);
    pending = null;
    return true;
  }
  const transfer = (winds, source) => {
    if (gl.isContextLost()) return false;
    const copied=take(winds);
    if (fence) return false;
    if (buffer) {
      read(0);
      fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
      if (fence) {
        flushed = false;
        pending = source;
        return copied;
      }
      useSynchronousRead();
    }
    if (gl.isContextLost()) return false;
    read(winds);
    if (deliver) deliver(winds, source);
    return true;
  };
  transfer.take=take;
  // Ignore the old transfer after a reset. Later transfers use the same
  // buffer in GL command order, without a blocking wait or a stale copy.
  transfer.ready = () => {
    if (!fence || gl.isContextLost()) return true;
    if (gl.clientWaitSync(fence, 0, 0) !== gl.TIMEOUT_EXPIRED) return true;
    // A second step can be due before the browser's end-of-frame submit.
    // Send outstanding commands once. Never wait here or flush every poll.
    if (!flushed) {
      gl.flush();
      flushed = true;
    }
    return false;
  };
  transfer.discard = () => {
    if (fence) gl.deleteSync(fence);
    fence = null;
    pending = null;
  };
  return transfer;
}
