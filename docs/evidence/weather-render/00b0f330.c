
/* Background_Customizable::RenderObject::ViewPortWrapCheck() */

void __thiscall Background_Customizable::RenderObject::ViewPortWrapCheck(RenderObject *this)

{
  float fVar1;
  
  if (this[0x2e] == (RenderObject)0x0) {
    if (this[0x2d] == (RenderObject)0x0) {
      return;
    }
  }
  else if ((*(float *)(this + 8) <= *(float *)(this + 0x234)) ||
          (*(float *)(this + (long)*(int *)(this + 0x318) * 8 + 0x30) < 0.0)) {
    if ((*(float *)(this + 8) < *(float *)(this + 0x230)) &&
       (*(float *)(this + (long)*(int *)(this + 0x318) * 8 + 0x30) <= 0.0)) {
      *(float *)(this + 8) = *(float *)(this + 0x234);
    }
  }
  else {
    *(undefined4 *)(this + 8) = *(undefined4 *)(this + 0x230);
  }
  if (this[0x2d] != (RenderObject)0x0) {
    fVar1 = *(float *)(this + 0xc);
    if ((fVar1 < *(float *)(this + 0x238)) &&
       (*(float *)(this + (long)*(int *)(this + 0x318) * 8 + 0x34) <= 0.0)) {
      fVar1 = *(float *)(this + 0x23c);
      *(float *)(this + 0xc) = fVar1;
    }
    if ((*(float *)(this + 0x23c) < fVar1) &&
       (0.0 <= *(float *)(this + (long)*(int *)(this + 0x318) * 8 + 0x34))) {
      *(float *)(this + 0xc) = *(float *)(this + 0x238);
    }
  }
  return;
}

