/* WARNING: Removing unreachable block (ram,0x00b0cda0) */
/* Background_Customizable::RenderObject::Init() */

void __thiscall Background_Customizable::RenderObject::Init(RenderObject *this)

{
  undefined4 local_30;
  undefined4 local_2c;

                    /* try { // try from 00b0cd58 to 00c0cd6b has its CatchHandler @ 00b0da1c */
  SurfaceAnim::SetupAnim(*(SurfaceAnim **)this,*(int *)(this + 0x2c8),*(int *)(this + 0x2cc));
  GetCamera();
                    /* try { // try from 00b0cd6c to 00c0cd7f has its CatchHandler @ 00b0da24 */
  WorldCamera::GetCamWorldPos();
  *(undefined4 *)(this + 0x41c) = local_30;
                    /* try { // try from 00b0cd80 to 00c0cd93 has its CatchHandler @ 00b0da2c */
  *(undefined4 *)(this + 0x420) = local_2c;
                    /* try { // try from 00b0cd98 to 00c0cdcf has its CatchHandler @ 00b0d950 */
  return;
}
