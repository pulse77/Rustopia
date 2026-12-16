/* Background_Pineapple::Background_Pineapple() */

void __thiscall Background_Pineapple::Background_Pineapple(Background_Pineapple *this)

{
                    /* try { // try from 00b305c0 to 00c30617 has its CatchHandler @ 00b30534 */
  Background::Background((Background *)this);
  *(undefined8 *)(this + 0xbc) = 0;
  *(undefined8 *)(this + 0xd0) = 0;
  *(undefined8 *)(this + 0xd8) = 0;
  *(undefined8 *)(this + 200) = 0;
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  *(undefined4 *)(this + 0x9c) = 0xaae;
  this[0x19] = (Background_Pineapple)0x1;
  this[0xa0] = (Background_Pineapple)0x1;
  this[0xa1] = (Background_Pineapple)0x1;
  *(undefined4 *)(this + 0xb8) = 0x42480000;
                    /* try { // try from 00b30618 to 00c3062b has its CatchHandler @ 00b31a60 */
  *(undefined ***)this = &PTR__Background_Pineapple_0147f4c0;
  return;
}
