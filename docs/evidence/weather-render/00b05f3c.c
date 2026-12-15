
/* Snowflake::Init(CL_Rectf, int) */

void __thiscall Snowflake::Init(Snowflake *this,float *param_2,int param_3)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  float fVar4;
  float fVar5;
  
  iVar1 = RandomRange(0,4);
  fVar4 = param_2[2];
  fVar5 = *param_2;
  uVar3 = RandomRangeFloat(0.0,360.0);
  *(undefined4 *)(this + 0x10) = uVar3;
  iVar2 = Random(2);
  if (param_3 == -1) {
    fVar4 = (float)RandomRangeFloat(*param_2,param_2[2]);
  }
  else {
    if (iVar2 != 0) {
      param_3 = iVar1;
    }
    fVar4 = (fVar4 - fVar5) * 0.03125;
    if (param_3 == 2) {
      fVar4 = *param_2 - fVar4;
    }
    else {
      if (param_3 == 1) {
        uVar3 = RandomRangeFloat(*param_2,param_2[2]);
        *(undefined4 *)this = uVar3;
        fVar4 = fVar4 + param_2[3];
        goto LAB_00b06030;
      }
      if (param_3 == 0) {
        uVar3 = RandomRangeFloat(*param_2,param_2[2]);
        *(undefined4 *)this = uVar3;
        fVar4 = param_2[1] - fVar4;
        goto LAB_00b06030;
      }
      fVar4 = fVar4 + param_2[2];
    }
  }
  *(float *)this = fVar4;
  fVar4 = (float)RandomRangeFloat(param_2[1],param_2[3]);
LAB_00b06030:
  *(float *)(this + 4) = fVar4;
  uVar3 = RandomRangeFloat(-30.0,30.0);
  *(undefined4 *)(this + 8) = uVar3;
  uVar3 = RandomRangeFloat(30.0,50.0);
  *(undefined4 *)(this + 0xc) = uVar3;
  return;
}

