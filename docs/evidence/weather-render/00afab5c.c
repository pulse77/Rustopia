/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Clouds::Render(CL_Vec2<float>, float, float, float) */

void __thiscall
Background_Clouds::Render
          (float param_1,float param_2,float param_3,Background_Clouds *this,float *param_5)

{
  int iVar1;
  long lVar2;
  long lVar3;
  uint uVar4;
  float *pfVar5;
  uint uVar6;
  ulong uVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  undefined8 local_88;
  float local_80;
  float fStack_7c;
  long local_78;

  lVar2 = ___stack_chk_guard;
                    /* try { // try from 00afab64 to 00bfab8b has its CatchHandler @ 00afdd1c */
  local_78 = ___stack_chk_guard;
  if (((0.4 < param_1) && (lVar3 = *(long *)(this + 0x88), lVar3 != 0)) &&
     (uVar4 = *(uint *)(this + 0x80), uVar4 != 0)) {
                    /* try { // try from 00afabcc to 00bfabdf has its CatchHandler @ 00afdd84 */
    uVar6 = 0;
                    /* try { // try from 00afabe4 to 00bfabfb has its CatchHandler @ 00afd7b0 */
    do {
      uVar7 = (ulong)uVar6;
      fVar10 = *(float *)(lVar3 + uVar7 * 0x1c + 0x10);
                    /* try { // try from 00afabfc to 00bfac0f has its CatchHandler @ 00afdd8c */
      if (param_2 <= fVar10) {
        if (param_3 <= fVar10) break;
                    /* try { // try from 00afac10 to 00bfac6f has its CatchHandler @ 00afd8e0 */
        pfVar5 = (float *)(lVar3 + uVar7 * 0x1c);
        fVar8 = *pfVar5;
        fVar9 = pfVar5[1];
        fVar11 = *param_5;
        fVar12 = param_5[1];
        local_80 = fVar10 * *(float *)(*(long *)(this + 0x90) + 0x28);
        fStack_7c = fVar10 * *(float *)(*(long *)(this + 0x90) + 0x2c);
        if (param_1 <= 0.8) {
          iVar1 = *(int *)(lVar3 + uVar7 * 0x1c + 0x18);
        }
        else {
          iVar1 = (int)(fVar10 * 255.0) + -0x100;
          *(int *)(lVar3 + uVar7 * 0x1c + 0x18) = iVar1;
        }
        local_88 = 0;
                    /* try { // try from 00afac90 to 00bfaca3 has its CatchHandler @ 00afddc4 */
        SurfaceAnim::BlitRotatedAnim
                  (fVar10 * fVar8 - fVar11,fVar10 * fVar9 - fVar12,0,this + 0x10,0,0,&local_80,0,
                   iVar1,&local_88,*(undefined1 *)(lVar3 + uVar7 * 0x1c + 0x14),0,0);
        uVar4 = *(uint *)(this + 0x80);
      }
      uVar6 = uVar6 + 1;
                    /* try { // try from 00afaca4 to 00bfaccf has its CatchHandler @ 00afd698 */
      if (uVar4 <= uVar6) break;
      lVar3 = *(long *)(this + 0x88);
    } while( true );
  }
  if (lVar2 == local_78) {
                    /* try { // try from 00afacd0 to 00bface3 has its CatchHandler @ 00afddcc */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
