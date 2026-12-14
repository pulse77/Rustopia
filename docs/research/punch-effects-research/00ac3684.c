
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* AvatarRenderData::UpdateBuild() */

void __thiscall AvatarRenderData::UpdateBuild(AvatarRenderData *this)

{
  long lVar1;
  long lVar2;
  AvatarRenderData AVar3;
  float fVar4;
  float fVar5;
  undefined4 uVar6;
  float fVar7;
  float fVar8;
  undefined8 local_88;
  float local_80;
  float local_7c;
  long local_78;

  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00ac35e4 with catch @ 00ac36b0 */
                    /* catch() { ... } // from try @ 00ac3830 with catch @ 00ac36b4
                       catch() { ... } // from try @ 00ac38b0 with catch @ 00ac36b4
                       catch() { ... } // from try @ 00ac3b6c with catch @ 00ac36b4 */
  local_78 = ___stack_chk_guard;
  local_88 = 0;
  fVar7 = *(float *)(this + 0x131c);
  fVar4 = *(float *)(this + 0x1250);
  AVar3 = this[0x12b4];
  if (fVar4 <= fVar7) {
                    /* try { // try from 00ac3750 to 00bc3763 has its CatchHandler @ 00ac3adc */
    if ((AVar3 != (AvatarRenderData)0x9) && (this[0x132d] == (AvatarRenderData)0x0)) {
      this[0x1285] = (AvatarRenderData)0x0;
                    /* try { // try from 00ac3768 to 00bc378b has its CatchHandler @ 00ac39f4 */
      *(float *)(this + 0x1324) = *(float *)(this + 0x1270) + fVar4 + -7.0 + 0.0;
                    /* try { // try from 00ac378c to 00bc379f has its CatchHandler @ 00ac3ae0 */
      *(float *)(this + 0x1328) = *(float *)(this + 0x1254) + -12.0 + *(float *)(this + 0x1274);
      if (*(long *)(this + 0x15d8) != 0) {
        *(undefined1 *)(*(long *)(this + 0x15d8) + 0xd9) = 0;
      }
    }
  }
  else {
                    /* try { // try from 00ac36e4 to 00bc36f7 has its CatchHandler @ 00ac3a64 */
    if ((AVar3 != (AvatarRenderData)0x9) && (this[0x132d] == (AvatarRenderData)0x0)) {
                    /* try { // try from 00ac36f8 to 00bc370b has its CatchHandler @ 00ac3a68 */
      this[0x1285] = (AvatarRenderData)0x1;
                    /* try { // try from 00ac3710 to 00bc3727 has its CatchHandler @ 00ac3a70 */
      *(float *)(this + 0x1324) = *(float *)(this + 0x1270) + fVar4 + -7.0 + 14.0;
      *(float *)(this + 0x1328) = *(float *)(this + 0x1254) + -12.0 + *(float *)(this + 0x1274);
      if (*(long *)(this + 0x15d8) != 0) {
        *(undefined1 *)(*(long *)(this + 0x15d8) + 0xd9) = 1;
      }
    }
  }
  fVar4 = fVar4 + -7.0 + (float)(-(char)this[0x1285] & 0xe);
                    /* try { // try from 00ac37c8 to 00bc37d3 has its CatchHandler @ 00ac3b88 */
  fVar8 = *(float *)(this + 0x1254) + -14.0;
  local_80 = fVar4;
  local_7c = fVar8;
  if ((*(short *)(this + 0x12) == 0x6f4) && (((byte)this[0x1246] & 1) == 0)) {
    fVar5 = *(float *)(this + 0x1320);
    local_88 = CONCAT44(fVar5,fVar7);
  }
  else {
                    /* try { // try from 00ac3800 to 00bc382f has its CatchHandler @ 00ac3b84 */
    fVar7 = (float)RandomRangeFloat(fVar7 + -16.0,fVar7 + 16.0);
    local_88 = CONCAT44(local_88._4_4_,fVar7);
    fVar5 = (float)RandomRangeFloat(*(float *)(this + 0x1320) + -16.0,
                                    *(float *)(this + 0x1320) + 16.0);
    local_88 = CONCAT44(fVar5,(undefined4)local_88);
  }
                    /* try { // try from 00ac3830 to 00bc3863 has its CatchHandler @ 00ac36b4 */
  fVar4 = atan2f(fVar5 - fVar8,fVar7 - fVar4);
  fVar4 = (fVar4 * 180.0) / 3.14159 + -90.0;
                    /* try { // try from 00ac3864 to 00bc3877 has its CatchHandler @ 00ac3b78 */
  if ((*(short *)(this + 0x12) == 0x6f4) && (((byte)this[0x1246] & 1) == 0)) {
                    /* try { // try from 00ac387c to 00bc38af has its CatchHandler @ 00ac3a2c */
    if (this[0x1285] != (AvatarRenderData)0x0) {
      fVar4 = -fVar4;
    }
    fVar4 = fVar4 + 45.0;
  }
  for (; fVar4 < 0.0; fVar4 = fVar4 + 360.0) {
  }
  for (; 360.0 <= fVar4; fVar4 = fVar4 + -360.0) {
  }
  fVar7 = (float)CL_Vec2<float>::distance((CL_Vec2<float> *)&local_88,(CL_Vec2 *)&local_80);
  fVar8 = 0.0;
  TurnAngleToward_Degrees((float *)(this + 0x12e8),0.0,*(float *)(this + 0x1334) * 300.0);
  AVar3 = (AvatarRenderData)0x1;
  if (local_7c <= *(float *)(this + 0x1320)) {
    AVar3 = (AvatarRenderData)0x2;
  }
  this[0x12f0] = AVar3;
  fVar5 = fVar7 / 48.0;
  if (fVar7 / 48.0 <= 0.01) {
    fVar5 = 0.01;
  }
  *(float *)(this + 0x12e4) = fVar4;
  *(float *)(this + 0x12c4) = fVar5;
  *(undefined4 *)(this + 0x12c0) = 0x3f800000;
  if ((*(short *)(this + 0x12) == 0x6f4) && (((byte)this[0x1246] & 1) == 0)) {
    *(undefined4 *)(this + 0x12d8) = 0;
    *(undefined4 *)(this + 0x12e0) = 0;
  }
  else {
    uVar6 = RandomRangeFloat(-2.0,1.0);
    *(undefined4 *)(this + 0x12d8) = uVar6;
    uVar6 = RandomRangeFloat(-2.0,1.0);
    fVar8 = *(float *)(this + 0x12d8);
    *(undefined4 *)(this + 0x12e0) = uVar6;
  }
  SetFloatWithTarget((float *)(this + 0x12d4),fVar8,*(float *)(this + 0x1334) * 100.0);
  SetFloatWithTarget((float *)(this + 0x12dc),*(float *)(this + 0x12e0),
                     *(float *)(this + 0x1334) * 100.0);
  fVar7 = *(float *)(this + 0x1334);
  fVar4 = fVar7 + *(float *)(this + 0x12bc);
  if (fVar4 <= 0.2) {
    *(float *)(this + 0x12bc) = fVar4;
    if (fVar4 < 0.05) goto LAB_00ac3ad0;
  }
  else {
                    /* catch() { ... } // from try @ 00ac3768 with catch @ 00ac39f4 */
    *(undefined4 *)(this + 0x12bc) = 0x3e4ccccd;
    fVar4 = 0.2;
  }
                    /* catch() { ... } // from try @ 00ac387c with catch @ 00ac3a2c */
  do {
    if (this[0x1286] == (AvatarRenderData)0x0) {
      if ((*(short *)(this + 0x12) == 0x6f4) && (((byte)this[0x1246] & 1) == 0)) {
        lVar2 = GetWorldRenderer();
                    /* WARNING: Load size is inaccurate */
                    /* catch() { ... } // from try @ 00ac36e4 with catch @ 00ac3a64 */
                    /* catch() { ... } // from try @ 00ac36f8 with catch @ 00ac3a68 */
                    /* catch() { ... } // from try @ 00ac3710 with catch @ 00ac3a70 */
        ParticleSystem::Add(*(ParticleSystem **)(this + 0x131c),*(undefined4 *)(this + 0x1320),0,
                            0x3f800000,0,lVar2 + 200,0x58,0);
        fVar4 = *(float *)(this + 0x12bc) + -0.05;
        *(float *)(this + 0x12bc) = fVar4;
      }
      else {
        lVar2 = GetWorldRenderer();
        ParticleSystem::Add((ParticleSystem *)(local_88 & 0xffffffff),local_88._4_4_,0,0x3f800000,0,
                            lVar2 + 200,1,0);
        fVar4 = *(float *)(this + 0x12bc);
      }
    }
    fVar4 = fVar4 + -0.05;
    *(float *)(this + 0x12bc) = fVar4;
  } while (0.05 <= fVar4);
  fVar7 = *(float *)(this + 0x1334);
LAB_00ac3ad0:
  fVar4 = *(float *)(this + 0x12f8);
                    /* catch() { ... } // from try @ 00ac3750 with catch @ 00ac3adc */
  *(float *)(this + 0x12f8) = fVar7 + fVar4;
                    /* catch() { ... } // from try @ 00ac378c with catch @ 00ac3ae0 */
  if (0.5 < fVar7 + fVar4) {
    this[0x12b4] = (AvatarRenderData)0x0;
  }
  if (lVar1 != local_78) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* try { // try from 00ac3b04 to 00bc3b0f has its CatchHandler @ 00ac3be0 */
  return;
}
