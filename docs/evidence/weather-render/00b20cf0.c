/* Background_Party::Background_Party() */

void __thiscall Background_Party::Background_Party(Background_Party *this)

{
                    /* catch() { ... } // from try @ 00b1fd1c with catch @ 00b20d00 */
  Background::Background((Background *)this);
                    /* catch() { ... } // from try @ 00b1fd64 with catch @ 00b20d08 */
  *(undefined8 *)(this + 0x128) = 0;
  *(undefined8 *)(this + 0x130) = 0;
                    /* catch() { ... } // from try @ 00b1fda4 with catch @ 00b20d10 */
  *(undefined8 *)(this + 0x118) = 0;
  *(undefined8 *)(this + 0x120) = 0;
  *(undefined8 *)(this + 0x108) = 0;
  *(undefined8 *)(this + 0x110) = 0;
                    /* catch() { ... } // from try @ 00b1fdb8 with catch @ 00b20d18 */
  *(undefined4 *)(this + 0xd0) = 0;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  *(undefined8 *)(this + 0x9c) = 6;
  *(undefined ***)this = &PTR__Background_Party_0147f320;
  return;
}
