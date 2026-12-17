/* AvatarRenderData::UpdateNod() */
void __thiscall AvatarRenderData::UpdateNod(AvatarRenderData *this)
{
  AvatarRenderData AVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  if ((10.0 < ABS(*(float *)(this + 0x1258))) || (10.0 < ABS(*(float *)(this + 0x125c)))) {
    this[0x12b4] = (AvatarRenderData)0x1;
    AVar1 = (AvatarRenderData)(this[0x12c8] == (AvatarRenderData)0x0);
    uVar3 = 0;
    if (!(bool)AVar1) {
      uVar3 = 0xc0000000;
    }
    uVar2 = 0xc0000000;
    if (!(bool)AVar1) {
      uVar2 = 0;
    }
    this[0x12f1] = AVar1;
    *(undefined4 *)(this + 0x12d8) = uVar3;
    *(undefined4 *)(this + 0x12e0) = uVar2;
    *(undefined4 *)(this + 0x12d4) = uVar3;
    *(undefined4 *)(this + 0x12dc) = uVar2;
    this[0x12c8] = (AvatarRenderData)('\x01' - (char)this[0x12c8]);
  }
  else {
    *(float *)(this + 0x12bc) = *(float *)(this + 0x1334) + *(float *)(this + 0x12bc);
    this[0x12f0] = (AvatarRenderData)0x8;
    TurnAngleToward_Degrees((float *)(this + 0x12e8),0.0,*(float *)(this + 0x1334) * 100.0);
                    /* catch() { ... } // from try @ 00ac3c68 with catch @ 00ac4308 */
    TurnAngleToward_Degrees((float *)(this + 0x12e4),270.0,*(float *)(this + 0x1334) * 300.0);
    SetFloatWithTarget((float *)(this + 0x12d4),*(float *)(this + 0x12d8),*(float *)(this + 0x1334))
    ;
    SetFloatWithTarget((float *)(this + 0x12dc),*(float *)(this + 0x12e0),*(float *)(this + 0x1334))
    ;
                    /* catch() { ... } // from try @ 00ac3d44 with catch @ 00ac4348 */
    *(undefined4 *)(this + 0x12cc) = 0;
    uVar3 = SinPulseByCustomTimerMS(500,(int)(*(float *)(this + 0x12bc) * 1000.0));
    *(undefined4 *)(this + 0x12d0) = uVar3;
    if (3.0 <= *(float *)(this + 0x12bc)) {
      *(undefined4 *)(this + 0x12bc) = 0;
                    /* catch() { ... } // from try @ 00ac3f04 with catch @ 00ac4380 */
      this[0x12b4] = (AvatarRenderData)0x0;
    }
  }
  return;
}
