/* Background_Clouds::Update() */

void __thiscall Background_Clouds::Update(Background_Clouds *this)

{
  undefined4 uVar1;
  undefined4 uVar2;
  long lVar3;
  Cloud *pCVar4;
  long lVar5;
  uint uVar6;
  float fVar7;
  float fVar8;
  float fVar9;

                    /* try { // try from 00afa950 to 00bfa96f has its CatchHandler @ 00afea84 */
  lVar3 = *(long *)(this + 0x88);
  if ((lVar3 != 0) && (*(int *)(this + 0x80) != 0)) {
                    /* try { // try from 00afa998 to 00bfa9d7 has its CatchHandler @ 00afd64c */
    uVar6 = 0;
    while( true ) {
      pCVar4 = (Cloud *)(lVar3 + (ulong)uVar6 * 0x1c);
      lVar5 = *(long *)(this + 0x90);
      uVar1 = *(undefined4 *)(this + 8);
      uVar2 = *(undefined4 *)(this + 0xc);
      fVar9 = *(float *)(pCVar4 + 8);
      lVar3 = GetBaseApp();
      fVar9 = *(float *)pCVar4 + fVar9 * *(float *)(lVar3 + 0x30c);
      *(float *)pCVar4 = fVar9;
                    /* try { // try from 00afa9d8 to 00bfa9eb has its CatchHandler @ 00afeaec */
      fVar7 = *(float *)(pCVar4 + 0x10);
      fVar8 = *(float *)(lVar5 + 0x30);
                    /* try { // try from 00afa9f0 to 00bfaa0b has its CatchHandler @ 00afe724 */
                    /* try { // try from 00afaa0c to 00bfaa1f has its CatchHandler @ 00afeaf4 */
      if ((fVar9 < (fVar8 + *(float *)(lVar5 + 0x28) * -197.0 * fVar7) / fVar7) ||
         ((fVar8 + (*(float *)(lVar5 + 0x38) - fVar8) * 1.4) / fVar7 < fVar9)) {
        Cloud::Init(pCVar4,lVar5,uVar1,uVar2);
                    /* try { // try from 00afaa48 to 00bfaa53 has its CatchHandler @ 00aff058 */
        *(float *)pCVar4 =
             (*(float *)(lVar5 + 0x30) + (*(float *)(lVar5 + 0x38) - *(float *)(lVar5 + 0x30)) * 1.2
             ) / *(float *)(pCVar4 + 0x10);
      }
      uVar6 = uVar6 + 1;
      if (*(uint *)(this + 0x80) <= uVar6) break;
      lVar3 = *(long *)(this + 0x88);
    }
  }
  return;
}
