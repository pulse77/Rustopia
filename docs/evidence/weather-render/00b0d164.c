/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::RenderObject::Update() */

void __thiscall Background_Customizable::RenderObject::Update(RenderObject *this)

{
  int iVar1;
  RenderObject RVar2;
  long lVar3;
  long lVar4;
  ulong uVar5;
  undefined4 uVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  int local_64;
  int local_60;
  int aiStack_5c [5];
  long local_48;

  lVar3 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b0c994 with catch @ 00b0d17c */
                    /* catch() { ... } // from try @ 00b0c8a4 with catch @ 00b0d184 */
  local_48 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b0c9a4 with catch @ 00b0d18c */
                    /* catch() { ... } // from try @ 00b0c8b4 with catch @ 00b0d194 */
                    /* catch() { ... } // from try @ 00b0c9e0 with catch @ 00b0d19c */
  if (*(int *)(this + 0x314) <= *(int *)(this + 0x318)) goto LAB_00b0d394;
  lVar4 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b0c8bc with catch @ 00b0d1a4 */
  fVar7 = (float)*(int *)(lVar4 + 0x308) / 1000.0;
  if (this[0x2c] == (RenderObject)0x0) {
    fVar8 = *(float *)(this + 0x310);
    uVar5 = (ulong)*(uint *)(this + 0x318);
    uVar6 = *(undefined4 *)(this + 0x31c);
  }
  else {
    uVar5 = *(ulong *)(this + 0x318);
    fVar8 = *(float *)(this + 0x310);
    lVar4 = (long)(uVar5 << 0x20) >> 0x1d;
    fVar9 = *(float *)(this + lVar4 + 0xb4);
    fVar10 = *(float *)(this + lVar4 + 0x34);
    *(float *)(this + 8) =
         fVar7 * (fVar8 * *(float *)(this + lVar4 + 0xb0) + *(float *)(this + lVar4 + 0x30)) +
         *(float *)(this + 8);
    *(float *)(this + 0xc) = fVar7 * (fVar8 * fVar9 + fVar10) + *(float *)(this + 0xc);
    uVar6 = (undefined4)(uVar5 >> 0x20);
    if (this[(long)(int)uVar5 + 0x335] != (RenderObject)0x0) {
      fVar9 = *(float *)(this + 0x388) + fVar7 * *(float *)(this + (long)(int)uVar5 * 4 + 0x348);
                    /* catch() { ... } // from try @ 00b0c9e8 with catch @ 00b0d234 */
      *(float *)(this + 0x388) = fVar9;
      if (360.0 < fVar9) {
        *(float *)(this + 0x388) = fVar9 + -360.0;
      }
    }
  }
  *(float *)(this + 0x310) = fVar7 + fVar8;
  if ((*(float *)(this + (long)(int)uVar5 * 4 + 0x2d0) <= fVar7 + fVar8) &&
     (1 < *(int *)(this + 0x314))) {
    iVar1 = (int)uVar5 + 1;
    *(undefined4 *)(this + 0x310) = 0;
    *(int *)(this + 0x318) = iVar1;
    if ((*(int *)(this + 0x314) <= iVar1) &&
       (*(undefined4 *)(this + 0x318) = 0, this[0x324] != (RenderObject)0x0)) {
      *(undefined4 *)(this + 8) = uVar6;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(this + 800);
    }
  }
  if (this[0x3f4] == (RenderObject)0x0) goto LAB_00b0d394;
  GetScreenRect();
  RVar2 = this[0x405];
  lVar4 = GetBaseApp();
  fVar8 = *(float *)(this + 0x400);
  fVar7 = -*(float *)(this + 0x408);
  if (RVar2 == (RenderObject)0x0) {
    fVar7 = *(float *)(this + 0x408);
  }
  fVar7 = *(float *)(this + 0x3f8) + ((float)*(int *)(lVar4 + 0x308) / 1000.0) * fVar7;
  *(float *)(this + 0x3f8) = fVar7;
  if (fVar7 <= fVar8) {
    fVar9 = *(float *)(this + 0x3fc);
    if (fVar7 < fVar9) {
      if (this[0x404] == (RenderObject)0x0) {
        fVar7 = fVar8 - (fVar9 - fVar7);
        goto LAB_00b0d35c;
      }
      fVar7 = fVar9 + (fVar9 - fVar7);
      *(float *)(this + 0x3f8) = fVar7;
      this[0x405] = (RenderObject)0x0;
    }
  }
  else if (this[0x404] == (RenderObject)0x0) {
    fVar7 = (fVar7 - fVar8) + *(float *)(this + 0x3fc);
LAB_00b0d35c:
    *(float *)(this + 0x3f8) = fVar7;
  }
  else {
    fVar7 = fVar8 - (fVar7 - fVar8);
    *(float *)(this + 0x3f8) = fVar7;
    this[0x405] = (RenderObject)0x1;
  }
  HSVToRGB(fVar7,1.0,1.0,aiStack_5c,&local_60,&local_64);
  *(uint *)(this + 0x3ec) = local_60 * 0x10000 + aiStack_5c[0] * 0x100 + local_64 * 0x1000000 | 0xff
  ;
LAB_00b0d394:
  if (lVar3 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
