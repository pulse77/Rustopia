/* Background_Blocks::Background_Blocks() */

void __thiscall Background_Blocks::Background_Blocks(Background_Blocks *this)

{
  Background::Background((Background *)this);
  *(undefined4 *)(this + 0xa4) = 0;
  *(undefined4 *)(this + 0xa8) = 0;
  this[0x19] = (Background_Blocks)0x1;
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined8 *)(this + 0x9c) = 0x3f8000000000000e;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  *(undefined ***)this = &PTR__Background_Blocks_0147f010;
  return;
}
