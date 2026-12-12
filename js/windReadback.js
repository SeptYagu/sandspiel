// The solver produces RGBA8 wind bytes in the currently bound framebuffer.
// Keep at most one outstanding GPU transfer, without blocking the normal path.
export function createWindReadback(gl, width, height, asynchronous) {
  const pack = gl.PIXEL_PACK_BUFFER;
  let buffer = asynchronous ? gl.createBuffer() : null;
  let fence = null;
  if (buffer) {
    gl.bindBuffer(pack, buffer);
    gl.bufferData(pack, width * height * 4, gl.STREAM_READ);
  }

  const read = destination =>
    gl.readPixels(0, 0, width, height, gl.RGBA, gl.UNSIGNED_BYTE, destination);

  const useSynchronousRead = winds => {
    if (fence) gl.deleteSync(fence);
    fence = null;
    gl.bindBuffer(pack, null);
    gl.deleteBuffer(buffer);
    buffer = null;
    if (!gl.isContextLost()) read(winds);
  };

  return winds => {
    if (gl.isContextLost()) return;
    if (!buffer) return read(winds);

    if (fence) {
      const status = gl.clientWaitSync(fence, 0, 0);
      if (status === gl.TIMEOUT_EXPIRED) return;
      if (status !== gl.ALREADY_SIGNALED && status !== gl.CONDITION_SATISFIED) {
        // A failed fence must not prevent all subsequent wind updates.
        useSynchronousRead(winds);
        return;
      }
      gl.getBufferSubData(pack, 0, winds);
      gl.deleteSync(fence);
    }

    read(0);
    fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    if (!fence) useSynchronousRead(winds);
  };
}
