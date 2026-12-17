/* AvatarRenderData::UpdateOMG() */
void __thiscall AvatarRenderData::UpdateOMG(AvatarRenderData *this)
{
  AvatarRenderData *pAVar1;
  undefined4 uVar2;
  AvatarRenderData AVar3;
  int iVar4;
  int iVar5;
  undefined4 uVar6;
  float fVar7;
                    /* try { // try from 00ac4ca4 to 00bc4cb7 has its CatchHandler @ 00acad78 */
                    /* try { // try from 00ac4cb8 to 00bc4ccb has its CatchHandler @ 00acad80 */
                    /* try { // try from 00ac4ccc to 00bc4ce7 has its CatchHandler @ 00acad88 */
  if ((10.0 < ABS(*(float *)(this + 0x1258))) || (10.0 < ABS(*(float *)(this + 0x125c)))) {
    this[0x12b4] = (AvatarRenderData)0x1;
    AVar3 = this[0x12c8];
    uVar6 = 0xc0000000;
    uVar2 = 0;
    if (AVar3 != (AvatarRenderData)0x0) {
      uVar6 = 0;
      uVar2 = 0xc0000000;
    }
    this[0x12f1] = (AvatarRenderData)(AVar3 == (AvatarRenderData)0x0);
    *(undefined4 *)(this + 0x12d8) = uVar2;
    *(undefined4 *)(this + 0x12e0) = uVar6;
    *(undefined4 *)(this + 0x12d4) = uVar2;
    *(undefined4 *)(this + 0x12dc) = uVar6;
    this[0x12c8] = (AvatarRenderData)('\x01' - (char)AVar3);
  }
  else {
    *(float *)(this + 0x12bc) = *(float *)(this + 0x1334) + *(float *)(this + 0x12bc);
    this[0x12f0] = (AvatarRenderData)0xb;
    pAVar1 = this + 0x12f1;
    AVar3 = *pAVar1;
    if ((char)AVar3 < '\0') {
                    /* try { // try from 00ac4d7c to 00bc4ed7 has its CatchHandler @ 00ac9430 */
      fVar7 = 180.0 - (float)(int)((byte)AVar3 - 0x80);
    }
    else {
      fVar7 = (float)(uint)(byte)AVar3 + 180.0;
    }
    TurnAngleToward_Degrees((float *)(this + 0x12e4),fVar7,*(float *)(this + 0x1334) * 900.0);
    TurnAngleToward_Degrees
              ((float *)(this + 0x12e8),360.0 - fVar7,*(float *)(this + 0x1334) * 900.0);
    fVar7 = *(float *)(this + 0x1334) + *(float *)(this + 0x12f8);
    *(float *)(this + 0x12f8) = fVar7;
    if (0.06 < fVar7) {
      *(float *)(this + 0x12f8) = fVar7 + -0.06;
      if ((char)*pAVar1 < '\0') {
        iVar5 = 0x14;
        iVar4 = 0;
      }
      else {
        iVar4 = 0x80;
        iVar5 = 0x94;
      }
      AVar3 = (AvatarRenderData)RandomRange(iVar4,iVar5);
      *pAVar1 = AVar3;
    }
    SetFloatWithTarget((float *)(this + 0x12d4),*(float *)(this + 0x12d8),*(float *)(this + 0x1334))
    ;
    SetFloatWithTarget((float *)(this + 0x12dc),*(float *)(this + 0x12e0),*(float *)(this + 0x1334))
    ;
    if (3.0 <= *(float *)(this + 0x12bc)) {
      *(undefined4 *)(this + 0x12bc) = 0;
      this[0x12b4] = (AvatarRenderData)0x0;
    }
  }
  return;
}
