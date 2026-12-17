/* AvatarRenderData::UpdateFoldArms() */
void __thiscall AvatarRenderData::UpdateFoldArms(AvatarRenderData *this)
{
  AvatarRenderData *pAVar1;
  AvatarRenderData *pAVar2;
  AvatarRenderData AVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  float fVar6;
  float fVar7;
  float fVar8;
                    /* try { // try from 00ac4590 to 00bc46a7 has its CatchHandler @ 00ac3be4 */
                    /* catch() { ... } // from try @ 00ac4560 with catch @ 00ac4594 */
                    /* catch() { ... } // from try @ 00ac404c with catch @ 00ac4598 */
  if ((10.0 < ABS(*(float *)(this + 0x1258))) || (10.0 < ABS(*(float *)(this + 0x125c)))) {
    this[0x12b4] = (AvatarRenderData)0x1;
    AVar3 = this[0x12c8];
    uVar5 = 0xc0000000;
    uVar4 = 0;
    if (AVar3 != (AvatarRenderData)0x0) {
      uVar5 = 0;
      uVar4 = 0xc0000000;
    }
    this[0x12f1] = (AvatarRenderData)(AVar3 == (AvatarRenderData)0x0);
    *(undefined4 *)(this + 0x12d8) = uVar4;
                    /* catch() { ... } // from try @ 00ac4020 with catch @ 00ac45ec */
    *(undefined4 *)(this + 0x12e0) = uVar5;
    *(undefined4 *)(this + 0x12d4) = uVar4;
    *(undefined4 *)(this + 0x12dc) = uVar5;
                    /* catch() { ... } // from try @ 00ac3ddc with catch @ 00ac45f8 */
    this[0x12c8] = (AvatarRenderData)('\x01' - (char)AVar3);
                    /* catch() { ... } // from try @ 00ac3f9c with catch @ 00ac45fc */
  }
  else {
                    /* catch() { ... } // from try @ 00ac3da4 with catch @ 00ac4600 */
    fVar8 = *(float *)(this + 0x1334);
                    /* catch() { ... } // from try @ 00ac3f64 with catch @ 00ac4604 */
    *(float *)(this + 0x12bc) = fVar8 + *(float *)(this + 0x12bc);
    this[0x12f0] = (AvatarRenderData)0x11;
    pAVar1 = this + 0x12f1;
    fVar6 = *(float *)(this + 0x12f8);
    if (*pAVar1 == (AvatarRenderData)0x0) {
      fVar7 = fVar6 + fVar8 * 3.0;
                    /* catch() { ... } // from try @ 00ac4448 with catch @ 00ac46a0 */
                    /* catch() { ... } // from try @ 00ac4528 with catch @ 00ac46a4 */
                    /* try { // try from 00ac46a8 to 00bc4713 has its CatchHandler @ 00ac46a8
                       catch() { ... } // from try @ 00ac46a8 with catch @ 00ac46a8
                       catch() { ... } // from try @ 00ac4738 with catch @ 00ac46a8
                       catch() { ... } // from try @ 00ac9390 with catch @ 00ac46a8 */
      if (1.0 <= fVar6) {
        fVar7 = 1.0;
      }
      pAVar2 = this + 0x12e8;
      *(float *)(this + 0x12f8) = fVar7;
      if (*(float *)(this + 0x12e8) <= 275.0) {
        SetFloatWithTarget((float *)pAVar2,275.0,fVar8 * 600.0);
        fVar8 = *(float *)(this + 0x1334);
      }
      else {
        fVar6 = *(float *)(this + 0x12e8) + fVar8 * 600.0;
        *(float *)pAVar2 = fVar6;
        if (360.0 <= fVar6) {
          *(float *)pAVar2 = fVar6 + -360.0;
        }
      }
      pAVar2 = this + 0x12e4;
                    /* try { // try from 00ac4714 to 00bc4727 has its CatchHandler @ 00aca92c */
      if (100.0 <= *(float *)(this + 0x12e4)) {
        SetFloatWithTarget((float *)pAVar2,100.0,fVar8 * 600.0);
      }
      else {
        fVar6 = *(float *)(this + 0x12e4) - fVar8 * 600.0;
        *(float *)pAVar2 = fVar6;
                    /* try { // try from 00ac4728 to 00bc4737 has its CatchHandler @ 00aca934 */
        if (fVar6 < 0.0) {
                    /* try { // try from 00ac4738 to 00bc475b has its CatchHandler @ 00ac46a8 */
          *(float *)pAVar2 = fVar6 + 360.0;
        }
      }
    }
    else {
      fVar7 = fVar6 + fVar8 * -3.0;
      if (fVar6 <= 0.0) {
        fVar7 = 0.0;
      }
      *(float *)(this + 0x12f8) = fVar7;
      TurnAngleToward_Degrees((float *)(this + 0x12e8),0.0,fVar8 * 150.0);
      TurnAngleToward_Degrees((float *)(this + 0x12e4),0.0,*(float *)(this + 0x1334) * 150.0);
    }
    SetFloatWithTarget((float *)(this + 0x12d4),*(float *)(this + 0x12d8),*(float *)(this + 0x1334))
    ;
                    /* try { // try from 00ac475c to 00bc476f has its CatchHandler @ 00aca988 */
    SetFloatWithTarget((float *)(this + 0x12dc),*(float *)(this + 0x12e0),*(float *)(this + 0x1334))
    ;
    if (*pAVar1 == (AvatarRenderData)0x0) {
      fVar6 = (float)SinGamePulseByMS(1000);
      fVar6 = fVar6 * 0.5;
    }
    else {
      fVar6 = 0.0;
                    /* try { // try from 00ac4778 to 00bc4783 has its CatchHandler @ 00aca990 */
    }
    *(float *)(this + 0x12cc) = fVar6;
    *(float *)(this + 0x12d0) = *(float *)(this + 0x12f8);
    if (9.0 < *(float *)(this + 0x12bc)) {
      *pAVar1 = (AvatarRenderData)0x1;
    }
    if ((10.0 <= *(float *)(this + 0x12bc)) ||
       ((*(float *)(this + 0x12f8) == 0.0 && (*pAVar1 == (AvatarRenderData)0x1)))) {
      *(undefined4 *)(this + 0x12bc) = 0;
      this[0x12b4] = (AvatarRenderData)0x0;
    }
  }
  return;
}
