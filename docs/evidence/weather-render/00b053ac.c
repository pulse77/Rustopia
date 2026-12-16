/* Background_Blank::Background_Blank() */

void __thiscall Background_Blank::Background_Blank(Background_Blank *this)

{
  Background::Background((Background *)this);
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
                    /* catch() { ... } // from try @ 00b04ae8 with catch @ 00b053d0 */
  *(undefined ***)this = &PTR__Background_Blank_0147ecc0;
                    /* catch() { ... } // from try @ 00b04afc with catch @ 00b053d8 */
                    /* catch() { ... } // from try @ 00b04b10 with catch @ 00b053e0 */
  return;
}
