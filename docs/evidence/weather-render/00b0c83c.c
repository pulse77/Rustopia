/* Background_Customizable::Background_Customizable() */

void __thiscall Background_Customizable::Background_Customizable(Background_Customizable *this)

{
                    /* try { // try from 00b0c844 to 00c0c84b has its CatchHandler @ 00b0d108 */
  Background::Background((Background *)this);
                    /* try { // try from 00b0c850 to 00c0c85b has its CatchHandler @ 00b0d110 */
                    /* try { // try from 00b0c860 to 00c0c867 has its CatchHandler @ 00b0d118 */
                    /* try { // try from 00b0c868 to 00c0c87b has its CatchHandler @ 00b0d148 */
  *(undefined ***)this = &PTR__Background_Customizable_0147eef0;
  memset(this + 0x220,0,0x48);
  *(undefined4 *)(this + 0x268) = 0xffffffff;
  memset(this + 0xa0,0,0x180);
  return;
}
