
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Snowflake::Update(CL_Rectf, float) */

undefined8 __thiscall Snowflake::Update(float param_1,Snowflake *this,float *param_3)

{
  long lVar1;
  long lVar2;
  float *pfVar3;
  undefined8 uVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  float local_78;
  float local_74;
  float local_70;
  float fStack_6c;
  float local_68;
  float local_64;
  float local_60;
  float local_5c;
  float local_58;
  float local_54;
  float local_50;
  float local_4c;
  long local_48;
  
  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00b069c0 to 00c069cb has its CatchHandler @ 00b06db8 */
  local_48 = ___stack_chk_guard;
  lVar2 = GetBaseApp();
                    /* try { // try from 00b069f8 to 00c06a27 has its CatchHandler @ 00b06a2c */
  fVar10 = (float)*(int *)(lVar2 + 0x308) / 1000.0;
                    /* try { // try from 00b06a28 to 00c06dbb has its CatchHandler @ 00b056d8 */
                    /* catch() { ... } // from try @ 00b069f8 with catch @ 00b06a2c */
                    /* catch() { ... } // from try @ 00b05d4c with catch @ 00b06a30 */
                    /* catch() { ... } // from try @ 00b05d60 with catch @ 00b06a38 */
  fVar7 = *(float *)(this + 4) + fVar10 * *(float *)(this + 0xc);
  fVar8 = fVar10 * param_1 + *(float *)this + *(float *)(this + 8) * fVar10;
  *(float *)this = fVar8;
  *(float *)(this + 4) = fVar7;
  *(float *)(this + 0x10) =
       *(float *)(this + 0x10) + fVar10 * 20.0 * (param_1 * 0.5 + *(float *)(this + 8)) * 0.5;
  fVar5 = param_3[2];
  fVar6 = *param_3;
  fVar9 = (fVar5 - fVar6) * 0.03125;
                    /* catch() { ... } // from try @ 00b05d7c with catch @ 00b06a70 */
  if (fVar6 - fVar9 <= fVar8) {
                    /* catch() { ... } // from try @ 00b05ddc with catch @ 00b06a98 */
    if (fVar8 <= fVar9 + fVar5) {
      fVar8 = param_3[3];
      if (fVar7 <= fVar9 + fVar8) {
        if (param_3[1] - fVar9 <= fVar7) {
          fVar5 = (float)RandomRangeFloat(fVar10 * -20.0,fVar10 * 20.0);
          *(float *)(this + 8) = fVar5 + *(float *)(this + 8);
          fVar5 = (float)RandomRangeFloat(fVar10 * -6.0,fVar10 * 12.0);
          uVar4 = 0;
          *(float *)(this + 0xc) = fVar5 + *(float *)(this + 0xc);
        }
        else {
                    /* catch() { ... } // from try @ 00b05eac with catch @ 00b06b38 */
                    /* catch() { ... } // from try @ 00b05ec0 with catch @ 00b06b40 */
                    /* catch() { ... } // from try @ 00b05ee8 with catch @ 00b06b48 */
          uVar4 = 1;
          local_88 = fVar6;
          fStack_84 = param_3[1];
          local_80 = fVar5;
          fStack_7c = fVar8;
          Init(this,&local_88,1);
        }
        goto LAB_00b06afc;
      }
      local_74 = param_3[1];
      uVar4 = 0;
      pfVar3 = &local_78;
      local_78 = fVar6;
      local_70 = fVar5;
      fStack_6c = fVar8;
    }
    else {
      local_64 = param_3[1];
      pfVar3 = &local_68;
      uVar4 = 2;
      local_5c = param_3[3];
      local_68 = fVar6;
      local_60 = fVar5;
    }
  }
  else {
                    /* catch() { ... } // from try @ 00b05d90 with catch @ 00b06a78 */
    local_54 = param_3[1];
                    /* catch() { ... } // from try @ 00b05da4 with catch @ 00b06a80 */
    pfVar3 = &local_58;
    uVar4 = 3;
                    /* catch() { ... } // from try @ 00b05dbc with catch @ 00b06a88 */
    local_4c = param_3[3];
    local_58 = fVar6;
    local_50 = fVar5;
                    /* catch() { ... } // from try @ 00b05dc8 with catch @ 00b06a90 */
  }
                    /* catch() { ... } // from try @ 00b05e18 with catch @ 00b06af0 */
  Init(this,pfVar3,uVar4);
                    /* catch() { ... } // from try @ 00b05e2c with catch @ 00b06af8 */
  uVar4 = 1;
LAB_00b06afc:
                    /* catch() { ... } // from try @ 00b05e40 with catch @ 00b06b00 */
  if (lVar1 == local_48) {
    return uVar4;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

