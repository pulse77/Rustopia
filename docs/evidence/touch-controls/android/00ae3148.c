/* AvatarRenderData::CanPunchOrBuildNow() */
uint __thiscall AvatarRenderData::CanPunchOrBuildNow(AvatarRenderData *this)
{
  long lVar1;
  lVar1 = *(long *)(this + 0x15d8);
  if (((lVar1 != 0) && (0.0 < *(float *)(lVar1 + 0xf4) + *(float *)(lVar1 + 0x100) * -0.5)) &&
     (*(float *)(lVar1 + 0x1b80) + *(float *)(lVar1 + 0x1b8c) * -0.5 == 0.0)) {
    return 0;
  }
  if ((byte)this[0x12b4] - 3 < 4) {
    return 6U >> (ulong)((byte)this[0x12b4] - 3 & 0xf) & 1;
  }
  return (uint)(*(short *)(this + 0x18) != 0x10a4);
}