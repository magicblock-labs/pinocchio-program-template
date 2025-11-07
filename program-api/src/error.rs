use pinocchio::program_error::{ProgramError, ToStr};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MyProgramError {
    // invalid instruction data
    InvalidInstruction,
    // account already initialized / in use
    AlreadyInUse,
}

impl From<MyProgramError> for ProgramError {
    fn from(e: MyProgramError) -> Self {
        Self::Custom(e as u32)
    }
}

impl ToStr for MyProgramError {
    fn to_str<E>(&self) -> &'static str
    where
        E: 'static + ToStr + TryFrom<u32>,
    {
        match self {
            MyProgramError::InvalidInstruction => "Error: Invalid instruction",
            MyProgramError::AlreadyInUse => "Error: Account already in use",
        }
    }
}

impl core::convert::TryFrom<u32> for MyProgramError {
    type Error = ProgramError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(MyProgramError::InvalidInstruction),
            1 => Ok(MyProgramError::AlreadyInUse),
            _ => Err(ProgramError::InvalidArgument),
        }
    }
}
